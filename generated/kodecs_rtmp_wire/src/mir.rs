// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![allow(clippy::undocumented_unsafe_blocks)]

use crate::rt;

#[cfg(not(all(target_endian = "little", any(target_pointer_width = "64", target_arch = "wasm32", target_arch = "arm"))))]
compile_error!("mir2rs translates for little-endian targets with 64 bits, and for wasm32 and arm");

const _: () = { rt::check_layout::<u64>(8, 8); rt::check_layout::<f64>(8, 8); };

/// `core::slice::RefSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T0_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T0_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T0_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T0_RefSlice, f1) == rt::pick(4, 8)); };

/// `kodecs_rtmp_wire::amf0::Values`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T2_Values {
    pub f0: T0_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T2_Values>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T2_Values, f0) == 0); assert!(core::mem::offset_of!(T2_Values, f1) == rt::pick(8, 16)); };

/// `kodecs_rtmp_wire::amf0::Amf0Error`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T3_Amf0Error(rt::Blob<{ 1 }, { 2 }, false>);
const _: () = { rt::check_layout::<T3_Amf0Error>(2, 1); };

impl T3_Amf0Error {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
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

impl rt::Enum for T3_Amf0Error {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, _ => rt::unreachable() }
    }
}

/// `core::result::Result<kodecs_rtmp_wire::amf0::Values, kodecs_rtmp_wire::amf0::Amf0Error>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T1_Result(rt::Blob<{ rt::pick(4, 8) }, { 3 }, true>);
const _: () = { rt::check_layout::<T1_Result>(rt::pick(12, 24), rt::pick(4, 8)); };

impl T1_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T2_Values) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T3_Amf0Error) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

}

impl rt::Enum for T1_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 1, _ => 0 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 1, _ => 0 } }
    }
}

/// `core::str::RefStr`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T7_RefStr {
    pub f0: T0_RefSlice,
}
const _: () = { rt::check_layout::<T7_RefStr>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T7_RefStr, f0) == 0); };

/// `kodecs_rtmp_wire::amf0::Properties`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T8_Properties {
    pub f0: T0_RefSlice,
}
const _: () = { rt::check_layout::<T8_Properties>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T8_Properties, f0) == 0); };

/// `kodecs_rtmp_wire::amf0::Value`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T6_Value(rt::Blob<{ 8 }, { rt::pick(2, 4) }, true>);
const _: () = { rt::check_layout::<T6_Value>(rt::pick(16, 32), 8); };

impl T6_Value {
    #[inline(always)]
    pub const unsafe fn v0(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: bool) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2(f0: T7_RefStr) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 1, 2, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 1, 2, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v3(f0: T8_Properties) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 1, 3, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 1, 3, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v4(f0: T2_Values) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 1, 4, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 1, 4, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v5() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 5, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v6() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 6, true);
        it
    }

}

impl rt::Enum for T6_Value {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, 4 => 4, 5 => 5, 6 => 6, _ => rt::unreachable() }
    }
}

/// `core::option::Option<kodecs_rtmp_wire::amf0::Value>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T5_Option(rt::Blob<{ 8 }, { rt::pick(2, 4) }, true>);
const _: () = { rt::check_layout::<T5_Option>(rt::pick(16, 32), 8); };

impl T5_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 255, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T6_Value) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T5_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 255 => 0, _ => 1 }
    }
}

/// `core::result::Result<core::option::Option<kodecs_rtmp_wire::amf0::Value>, kodecs_rtmp_wire::amf0::Amf0Error>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T4_Result(rt::Blob<{ 8 }, { rt::pick(2, 4) }, true>);
const _: () = { rt::check_layout::<T4_Result>(rt::pick(16, 32), 8); };

impl T4_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T5_Option) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T3_Amf0Error) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 254, true);
        it
    }

}

impl rt::Enum for T4_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 254 => 1, _ => 0 }
    }
}

/// `kodecs_rtmp_wire::amf0::Property`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T11_Property {
    pub f0: T7_RefStr,
    pub f1: T6_Value,
}
const _: () = { rt::check_layout::<T11_Property>(rt::pick(24, 48), 8); assert!(core::mem::offset_of!(T11_Property, f0) == 0); assert!(core::mem::offset_of!(T11_Property, f1) == rt::pick(8, 16)); };

/// `core::option::Option<kodecs_rtmp_wire::amf0::Property>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T10_Option(rt::Blob<{ 8 }, { rt::pick(3, 6) }, true>);
const _: () = { rt::check_layout::<T10_Option>(rt::pick(24, 48), 8); };

impl T10_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 8, 1, 255, true); } else { rt::put_tag(start, 16, 1, 255, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T11_Property) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T10_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 8, 1, is_aligned) { 255 => 0, _ => 1 } } else { match rt::tag(start, 16, 1, is_aligned) { 255 => 0, _ => 1 } }
    }
}

/// `core::result::Result<core::option::Option<kodecs_rtmp_wire::amf0::Property>, kodecs_rtmp_wire::amf0::Amf0Error>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T9_Result(rt::Blob<{ 8 }, { rt::pick(3, 6) }, true>);
const _: () = { rt::check_layout::<T9_Result>(rt::pick(24, 48), 8); };

impl T9_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T10_Option) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T3_Amf0Error) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 0, f0); rt::put_tag(start, 8, 1, 254, true); } else { rt::put(start, 0, f0); rt::put_tag(start, 16, 1, 254, true); }
        it
    }

}

impl rt::Enum for T9_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 8, 1, is_aligned) { 254 => 1, _ => 0 } } else { match rt::tag(start, 16, 1, is_aligned) { 254 => 1, _ => 0 } }
    }
}

/// `alloc::vec::Header<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T13_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T13_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T13_Header, f0) == 0); assert!(core::mem::offset_of!(T13_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T13_Header, f2) == rt::pick(8, 16)); };

/// `alloc::alloc::Global`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T14_Global {
}
const _: () = { rt::check_layout::<T14_Global>(0, 1); };

/// `alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T12_Vec {
    pub f0: T13_Header,
    pub f1: T14_Global,
}
const _: () = { rt::check_layout::<T12_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T12_Vec, f0) == 0); assert!(core::mem::offset_of!(T12_Vec, f1) == rt::pick(12, 24)); };

/// `kodecs_rtmp_wire::amf0::EncodeError`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T16_EncodeError(rt::Blob<{ 1 }, { 2 }, false>);
const _: () = { rt::check_layout::<T16_EncodeError>(2, 1); };

impl T16_EncodeError {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 255, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T3_Amf0Error) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T16_EncodeError {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 255 => 0, _ => 1 }
    }
}

/// `core::result::Result<(), kodecs_rtmp_wire::amf0::EncodeError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T15_Result(rt::Blob<{ 1 }, { 2 }, false>);
const _: () = { rt::check_layout::<T15_Result>(2, 1); };

impl T15_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: ()) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0); rt::put_tag(start, 0, 1, 254, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T16_EncodeError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T15_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 254 => 0, _ => 1 }
    }
}

/// `kodecs_rtmp_wire::handshake::Side`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T17_Side(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T17_Side>(1, 1); };

impl T17_Side {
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

impl rt::Enum for T17_Side {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `kodecs_rtmp_wire::handshake::Stage`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T20_Stage(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T20_Stage>(1, 1); };

impl T20_Stage {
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

impl rt::Enum for T20_Stage {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, 4 => 4, _ => rt::unreachable() }
    }
}

/// `kodecs_rtmp_wire::handshake::Handshake`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T19_Handshake {
    pub f0: T17_Side,
    pub f1: T20_Stage,
    pub f2: T12_Vec,
    pub f3: T12_Vec,
}
const _: () = { rt::check_layout::<T19_Handshake>(rt::pick(28, 56), rt::pick(4, 8)); assert!(core::mem::offset_of!(T19_Handshake, f0) == 0); assert!(core::mem::offset_of!(T19_Handshake, f1) == 1); assert!(core::mem::offset_of!(T19_Handshake, f2) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T19_Handshake, f3) == rt::pick(16, 32)); };

/// `core::option::Option<kodecs_rtmp_wire::handshake::Handshake>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T18_Option(rt::Blob<{ rt::pick(4, 8) }, { 7 }, true>);
const _: () = { rt::check_layout::<T18_Option>(rt::pick(28, 56), rt::pick(4, 8)); };

impl T18_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T19_Handshake) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T18_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 2 => 0, _ => 1 }
    }
}

/// `kodecs_rtmp_wire::handshake::HandshakeError`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T22_HandshakeError(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T22_HandshakeError>(1, 1); };

impl T22_HandshakeError {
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

impl rt::Enum for T22_HandshakeError {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::result::Result<bool, kodecs_rtmp_wire::handshake::HandshakeError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T21_Result(rt::Blob<{ 1 }, { 2 }, false>);
const _: () = { rt::check_layout::<T21_Result>(2, 1); };

impl T21_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: bool) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T22_HandshakeError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T21_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `kodecs_rtmp_wire::chunk::Stage`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T24_Stage(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T24_Stage>(1, 1); };

impl T24_Stage {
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

impl rt::Enum for T24_Stage {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, _ => rt::unreachable() }
    }
}

/// `alloc::vec::Header<kodecs_rtmp_wire::chunk::Stream>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T26_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T26_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T26_Header, f0) == 0); assert!(core::mem::offset_of!(T26_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T26_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<kodecs_rtmp_wire::chunk::Stream, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T25_Vec {
    pub f0: T26_Header,
    pub f1: T14_Global,
}
const _: () = { rt::check_layout::<T25_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T25_Vec, f0) == 0); assert!(core::mem::offset_of!(T25_Vec, f1) == rt::pick(12, 24)); };

/// `kodecs_rtmp_wire::chunk::Decoder`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T23_Decoder {
    pub f0: usize,
    pub f1: T24_Stage,
    pub f2: T25_Vec,
    pub f3: usize,
    pub f4: usize,
    pub f5: T12_Vec,
    pub f6: usize,
}
const _: () = { rt::check_layout::<T23_Decoder>(rt::pick(44, 88), rt::pick(4, 8)); assert!(core::mem::offset_of!(T23_Decoder, f0) == 0); assert!(core::mem::offset_of!(T23_Decoder, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T23_Decoder, f2) == rt::pick(8, 16)); assert!(core::mem::offset_of!(T23_Decoder, f3) == rt::pick(20, 40)); assert!(core::mem::offset_of!(T23_Decoder, f4) == rt::pick(24, 48)); assert!(core::mem::offset_of!(T23_Decoder, f5) == rt::pick(28, 56)); assert!(core::mem::offset_of!(T23_Decoder, f6) == rt::pick(40, 80)); };

/// `kodecs_rtmp_wire::chunk::Message`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T29_Message {
    pub f0: u32,
    pub f1: u8,
    pub f2: u32,
    pub f3: T12_Vec,
}
const _: () = { rt::check_layout::<T29_Message>(rt::pick(24, 40), rt::pick(4, 8)); assert!(core::mem::offset_of!(T29_Message, f0) == 0); assert!(core::mem::offset_of!(T29_Message, f1) == 4); assert!(core::mem::offset_of!(T29_Message, f2) == 8); assert!(core::mem::offset_of!(T29_Message, f3) == rt::pick(12, 16)); };

/// `core::option::Option<kodecs_rtmp_wire::chunk::Message>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T28_Option(rt::Blob<{ rt::pick(4, 8) }, { rt::pick(6, 5) }, true>);
const _: () = { rt::check_layout::<T28_Option>(rt::pick(24, 40), rt::pick(4, 8)); };

impl T28_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 12, 4, 0, true); } else { rt::put_tag(start, 16, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T29_Message) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T28_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 12, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 16, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `kodecs_rtmp_wire::chunk::ChunkError`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T30_ChunkError(rt::Blob<{ 4 }, { 2 }, false>);
const _: () = { rt::check_layout::<T30_ChunkError>(8, 4); };

impl T30_ChunkError {
    #[inline(always)]
    pub const unsafe fn v0(f0: u32) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 4, 1, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 4, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v3() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 4, 3, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v4(f0: u32) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 4, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v5() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 4, 5, true);
        it
    }

}

impl rt::Enum for T30_ChunkError {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, 4 => 4, 5 => 5, _ => rt::unreachable() }
    }
}

/// `core::result::Result<core::option::Option<kodecs_rtmp_wire::chunk::Message>, kodecs_rtmp_wire::chunk::ChunkError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T27_Result(rt::Blob<{ rt::pick(4, 8) }, { rt::pick(7, 6) }, true>);
const _: () = { rt::check_layout::<T27_Result>(rt::pick(28, 48), rt::pick(4, 8)); };

impl T27_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T28_Option) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 4, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T30_ChunkError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true);
        it
    }

}

impl rt::Enum for T27_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `kodecs_rtmp_wire::serializer::Outgoing`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T31_Outgoing {
    pub f0: u32,
    pub f1: u8,
    pub f2: u32,
    pub f3: T0_RefSlice,
}
const _: () = { rt::check_layout::<T31_Outgoing>(rt::pick(20, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T31_Outgoing, f0) == 0); assert!(core::mem::offset_of!(T31_Outgoing, f1) == 4); assert!(core::mem::offset_of!(T31_Outgoing, f2) == 8); assert!(core::mem::offset_of!(T31_Outgoing, f3) == rt::pick(12, 16)); };

/// `kodecs_rtmp_wire::serializer::Options`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T32_Options {
    pub f0: bool,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T32_Options>(2, 1); assert!(core::mem::offset_of!(T32_Options, f0) == 0); assert!(core::mem::offset_of!(T32_Options, f1) == 1); };

/// `kodecs_rtmp_wire::header::Header`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T36_Header {
    pub f0: u32,
    pub f1: u32,
    pub f2: u32,
    pub f4: u32,
    pub f3: u8,
}
const _: () = { rt::check_layout::<T36_Header>(20, 4); assert!(core::mem::offset_of!(T36_Header, f0) == 0); assert!(core::mem::offset_of!(T36_Header, f1) == 4); assert!(core::mem::offset_of!(T36_Header, f2) == 8); assert!(core::mem::offset_of!(T36_Header, f4) == 12); assert!(core::mem::offset_of!(T36_Header, f3) == 16); };

/// `kodecs_rtmp_wire::serializer::Previous`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T35_Previous {
    pub f0: T36_Header,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T35_Previous>(24, 4); assert!(core::mem::offset_of!(T35_Previous, f0) == 0); assert!(core::mem::offset_of!(T35_Previous, f1) == 20); };

/// `core::option::Option<kodecs_rtmp_wire::serializer::Previous>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T34_Option(rt::Blob<{ 4 }, { 6 }, false>);
const _: () = { rt::check_layout::<T34_Option>(24, 4); };

impl T34_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 20, 1, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T35_Previous) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T34_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 20, 1, is_aligned) { 2 => 0, _ => 1 }
    }
}

/// `kodecs_rtmp_wire::serializer::Encoder`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T33_Encoder {
    pub f0: usize,
    pub f1: [T34_Option; 5],
}
const _: () = { rt::check_layout::<T33_Encoder>(rt::pick(124, 128), rt::pick(4, 8)); assert!(core::mem::offset_of!(T33_Encoder, f0) == 0); assert!(core::mem::offset_of!(T33_Encoder, f1) == rt::pick(4, 8)); };

/// `kodecs_rtmp_wire::cases::Trace`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T37_Trace {
    pub f0: T12_Vec,
}
const _: () = { rt::check_layout::<T37_Trace>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T37_Trace, f0) == 0); };

/// `core::option::Option<kodecs_rtmp_wire::cases::Trace>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T38_Option(rt::Blob<{ rt::pick(4, 8) }, { 3 }, true>);
const _: () = { rt::check_layout::<T38_Option>(rt::pick(12, 24), rt::pick(4, 8)); };

impl T38_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T37_Trace) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T38_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `kodecs_rtmp_wire::amf0::Reader`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T39_Reader {
    pub f0: T0_RefSlice,
}
const _: () = { rt::check_layout::<T39_Reader>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T39_Reader, f0) == 0); };

/// `core::result::Result<kodecs_rtmp_wire::amf0::Value, kodecs_rtmp_wire::amf0::Amf0Error>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T40_Result(rt::Blob<{ 8 }, { rt::pick(2, 4) }, true>);
const _: () = { rt::check_layout::<T40_Result>(rt::pick(16, 32), 8); };

impl T40_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T6_Value) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T3_Amf0Error) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 255, true);
        it
    }

}

impl rt::Enum for T40_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 255 => 1, _ => 0 }
    }
}

/// `core::result::Result<core::str::RefStr, kodecs_rtmp_wire::amf0::Amf0Error>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T41_Result(rt::Blob<{ rt::pick(4, 8) }, { 2 }, true>);
const _: () = { rt::check_layout::<T41_Result>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T41_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T7_RefStr) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T3_Amf0Error) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

}

impl rt::Enum for T41_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 1, _ => 0 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 1, _ => 0 } }
    }
}

/// `core::panicking::Location`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T42_Location(rt::Blob<{ 8 }, { 2 }, true>);
const _: () = { rt::check_layout::<T42_Location>(16, 8); };

impl T42_Location {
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

impl rt::Enum for T42_Location {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `kodecs_rtmp_wire::chunk::Assembly`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T43_Assembly {
    pub f0: T36_Header,
    pub f1: T12_Vec,
}
const _: () = { rt::check_layout::<T43_Assembly>(rt::pick(32, 48), rt::pick(4, 8)); assert!(core::mem::offset_of!(T43_Assembly, f0) == 0); assert!(core::mem::offset_of!(T43_Assembly, f1) == rt::pick(20, 24)); };

/// `core::option::Option<kodecs_rtmp_wire::chunk::Assembly>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T45_Option(rt::Blob<{ rt::pick(4, 8) }, { rt::pick(8, 6) }, true>);
const _: () = { rt::check_layout::<T45_Option>(rt::pick(32, 48), rt::pick(4, 8)); };

impl T45_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 20, 4, 0, true); } else { rt::put_tag(start, 24, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T43_Assembly) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T45_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 20, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 24, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `kodecs_rtmp_wire::chunk::Stream`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T44_Stream {
    pub f0: u32,
    pub f1: T36_Header,
    pub f2: T45_Option,
}
const _: () = { rt::check_layout::<T44_Stream>(rt::pick(56, 72), rt::pick(4, 8)); assert!(core::mem::offset_of!(T44_Stream, f0) == 0); assert!(core::mem::offset_of!(T44_Stream, f1) == 4); assert!(core::mem::offset_of!(T44_Stream, f2) == 24); };

/// `core::option::Option<usize>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T46_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }, false>);
const _: () = { rt::check_layout::<T46_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T46_Option {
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

impl rt::Enum for T46_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::slice::MutSlice<kodecs_rtmp_wire::chunk::Stream>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T47_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T47_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T47_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T47_MutSlice, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<u8, kodecs_rtmp_wire::header::Header>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T48_generated_5515cc7a453fbe40 {
    pub f0: u8,
    pub f1: T36_Header,
}
const _: () = { rt::check_layout::<T48_generated_5515cc7a453fbe40>(24, 4); assert!(core::mem::offset_of!(T48_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T48_generated_5515cc7a453fbe40, f1) == 4); };

/// `generated_5515cc7a453fbe40<core::slice::RefSlice<u8>, core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T49_generated_5515cc7a453fbe40 {
    pub f0: T0_RefSlice,
    pub f1: T0_RefSlice,
}
const _: () = { rt::check_layout::<T49_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T49_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T49_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `core::option::Option<kodecs_rtmp_wire::amf0::Values>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T50_Option(rt::Blob<{ rt::pick(4, 8) }, { 3 }, true>);
const _: () = { rt::check_layout::<T50_Option>(rt::pick(12, 24), rt::pick(4, 8)); };

impl T50_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T2_Values) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T50_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `kodecs_rtmp_wire::cases::Pieces`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T51_Pieces {
    pub f0: T0_RefSlice,
    pub f1: u32,
}
const _: () = { rt::check_layout::<T51_Pieces>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T51_Pieces, f0) == 0); assert!(core::mem::offset_of!(T51_Pieces, f1) == rt::pick(8, 16)); };

/// `generated_5515cc7a453fbe40<u8, core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T52_generated_5515cc7a453fbe40 {
    pub f0: u8,
    pub f1: T0_RefSlice,
}
const _: () = { rt::check_layout::<T52_generated_5515cc7a453fbe40>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T52_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T52_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `core::option::Option<generated_5515cc7a453fbe40<core::slice::RefSlice<u8>, core::slice::RefSlice<u8>>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T53_Option(rt::Blob<{ rt::pick(4, 8) }, { 4 }, true>);
const _: () = { rt::check_layout::<T53_Option>(rt::pick(16, 32), rt::pick(4, 8)); };

impl T53_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T49_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T53_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::result::Result<u8, kodecs_rtmp_wire::amf0::Amf0Error>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T54_Result(rt::Blob<{ 1 }, { 2 }, false>);
const _: () = { rt::check_layout::<T54_Result>(2, 1); };

impl T54_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 255, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T3_Amf0Error) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T54_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 255 => 0, _ => 1 }
    }
}

/// `core::result::Result<u64, kodecs_rtmp_wire::amf0::Amf0Error>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T55_Result(rt::Blob<{ 8 }, { 2 }, false>);
const _: () = { rt::check_layout::<T55_Result>(16, 8); };

impl T55_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 8, f0); rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T3_Amf0Error) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T55_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::result::Result<core::slice::RefSlice<u8>, kodecs_rtmp_wire::amf0::Amf0Error>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T56_Result(rt::Blob<{ rt::pick(4, 8) }, { 2 }, true>);
const _: () = { rt::check_layout::<T56_Result>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T56_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T0_RefSlice) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T3_Amf0Error) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

}

impl rt::Enum for T56_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 1, _ => 0 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 1, _ => 0 } }
    }
}

/// `core::str::utf8::Utf8Error`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T58_Utf8Error {
    pub f0: usize,
    pub f1: T46_Option,
}
const _: () = { rt::check_layout::<T58_Utf8Error>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T58_Utf8Error, f0) == 0); assert!(core::mem::offset_of!(T58_Utf8Error, f1) == rt::pick(4, 8)); };

/// `core::result::Result<core::str::RefStr, core::str::utf8::Utf8Error>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T57_Result(rt::Blob<{ rt::pick(4, 8) }, { 4 }, true>);
const _: () = { rt::check_layout::<T57_Result>(rt::pick(16, 32), rt::pick(4, 8)); };

impl T57_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T7_RefStr) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T58_Utf8Error) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T57_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>, core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T59_closure_1 {
    pub f0: T0_RefSlice,
}
const _: () = { rt::check_layout::<T59_closure_1>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T59_closure_1, f0) == 0); };

/// `core::str::parse::IntErrorKind`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T62_IntErrorKind(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T62_IntErrorKind>(1, 1); };

impl T62_IntErrorKind {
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

impl rt::Enum for T62_IntErrorKind {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, 4 => 4, _ => rt::unreachable() }
    }
}

/// `core::num::TryFromIntError`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T61_TryFromIntError {
    pub f0: T62_IntErrorKind,
}
const _: () = { rt::check_layout::<T61_TryFromIntError>(1, 1); assert!(core::mem::offset_of!(T61_TryFromIntError, f0) == 0); };

/// `core::result::Result<u16, core::num::TryFromIntError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T60_Result(rt::Blob<{ 2 }, { 2 }, false>);
const _: () = { rt::check_layout::<T60_Result>(4, 2); };

impl T60_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: u16) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 2, f0); rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T61_TryFromIntError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T60_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::result::Result<u32, core::num::TryFromIntError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T63_Result(rt::Blob<{ 4 }, { 2 }, false>);
const _: () = { rt::check_layout::<T63_Result>(8, 4); };

impl T63_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: u32) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T61_TryFromIntError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T63_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::ops::range::RangeTo<usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T64_RangeTo {
    pub f0: usize,
}
const _: () = { rt::check_layout::<T64_RangeTo>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T64_RangeTo, f0) == 0); };

/// `core::ops::range::RangeFrom<usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T65_RangeFrom {
    pub f0: usize,
}
const _: () = { rt::check_layout::<T65_RangeFrom>(rt::pick(4, 8), rt::pick(4, 8)); assert!(core::mem::offset_of!(T65_RangeFrom, f0) == 0); };

/// `core::ops::range::Range<usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T66_Range {
    pub f0: usize,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T66_Range>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T66_Range, f0) == 0); assert!(core::mem::offset_of!(T66_Range, f1) == rt::pick(4, 8)); };

/// `core::option::Option<[u8; 32]>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T67_Option(rt::Blob<{ 1 }, { 33 }, false>);
const _: () = { rt::check_layout::<T67_Option>(33, 1); };

impl T67_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: [u8; 32]) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T67_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `generated_7f443bcd057b90f4`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T68_generated_7f443bcd057b90f4(rt::Blob<{ 1 }, { 0 }, false>);
const _: () = { rt::check_layout::<T68_generated_7f443bcd057b90f4>(0, 1); };

impl T68_generated_7f443bcd057b90f4 {
}

impl rt::Enum for T68_generated_7f443bcd057b90f4 {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        rt::unreachable()
    }
}

/// `kodecs_rtmp_wire::chunk::Step`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T69_Step(rt::Blob<{ rt::pick(4, 8) }, { rt::pick(7, 6) }, true>);
const _: () = { rt::check_layout::<T69_Step>(rt::pick(28, 48), rt::pick(4, 8)); };

impl T69_Step {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 1, true); } else { rt::put_tag(start, 0, 8, 1, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v2(f0: T29_Message) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 2, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 2, true); }
        it
    }

}

impl rt::Enum for T69_Step {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, 2 => 2, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, 2 => 2, _ => rt::unreachable() } }
    }
}

/// `core::result::Result<bool, kodecs_rtmp_wire::chunk::ChunkError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T70_Result(rt::Blob<{ 4 }, { 2 }, false>);
const _: () = { rt::check_layout::<T70_Result>(8, 4); };

impl T70_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: bool) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 4294967295, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T30_ChunkError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T70_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 4, is_aligned) { 4294967295 => 0, _ => 1 }
    }
}

/// `core::result::Result<kodecs_rtmp_wire::chunk::Step, kodecs_rtmp_wire::chunk::ChunkError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T71_Result(rt::Blob<{ rt::pick(4, 8) }, { rt::pick(7, 6) }, true>);
const _: () = { rt::check_layout::<T71_Result>(rt::pick(28, 48), rt::pick(4, 8)); };

impl T71_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T69_Step) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T30_ChunkError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 4294967295, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 18446744073709551615, true); }
        it
    }

}

impl rt::Enum for T71_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 4294967295 => 1, _ => 0 } } else { match rt::tag(start, 0, 8, is_aligned) { 18446744073709551615 => 1, _ => 0 } }
    }
}

/// `core::slice::RefSlice<kodecs_rtmp_wire::chunk::Stream>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T72_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T72_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T72_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T72_RefSlice, f1) == rt::pick(4, 8)); };

/// `core::slice::iter::Iter<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T73_Iter {
    pub f0: T0_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T73_Iter>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T73_Iter, f0) == 0); assert!(core::mem::offset_of!(T73_Iter, f1) == rt::pick(8, 16)); };

/// `core::option::Option<non_null>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T74_Option(rt::Blob<{ rt::pick(4, 8) }, { 1 }, true>);
const _: () = { rt::check_layout::<T74_Option>(rt::pick(4, 8), rt::pick(4, 8)); };

impl T74_Option {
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

impl rt::Enum for T74_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::result::Result<u32, usize>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T75_Result(rt::Blob<{ rt::pick(4, 8) }, { 2 }, false>);
const _: () = { rt::check_layout::<T75_Result>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T75_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: u32) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: usize) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 4, 1, true); }
        it
    }

}

impl rt::Enum for T75_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::result::Result<bool, bool>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T76_Result(rt::Blob<{ 1 }, { 2 }, false>);
const _: () = { rt::check_layout::<T76_Result>(2, 1); };

impl T76_Result {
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

impl rt::Enum for T76_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::slice::MutSlice<core::slot::Slot<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T77_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T77_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T77_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T77_MutSlice, f1) == rt::pick(4, 8)); };

/// `kodecs_rtmp_wire::sha256::Sha256`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T78_Sha256 {
    pub f1: [u8; 64],
    pub f0: [u32; 8],
    pub f2: usize,
    pub f3: u64,
}
const _: () = { rt::check_layout::<T78_Sha256>(112, 8); assert!(core::mem::offset_of!(T78_Sha256, f1) == 0); assert!(core::mem::offset_of!(T78_Sha256, f0) == 64); assert!(core::mem::offset_of!(T78_Sha256, f2) == 96); assert!(core::mem::offset_of!(T78_Sha256, f3) == 104); };

/// `core::panicking::LocationText`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T79_LocationText {
    pub f1: usize,
    pub f0: [u8; 277],
}
const _: () = { rt::check_layout::<T79_LocationText>(rt::pick(284, 288), rt::pick(4, 8)); assert!(core::mem::offset_of!(T79_LocationText, f1) == 0); assert!(core::mem::offset_of!(T79_LocationText, f0) == rt::pick(4, 8)); };

/// `core::alloc::allocator::AllocError`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T81_AllocError {
}
const _: () = { rt::check_layout::<T81_AllocError>(0, 1); };

/// `core::result::Result<non_null, core::alloc::allocator::AllocError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T80_Result(rt::Blob<{ rt::pick(4, 8) }, { 1 }, true>);
const _: () = { rt::check_layout::<T80_Result>(rt::pick(4, 8), rt::pick(4, 8)); };

impl T80_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T81_AllocError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 0, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 0, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

}

impl rt::Enum for T80_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 1, _ => 0 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 1, _ => 0 } }
    }
}

/// `kodecs_rtmp_wire::chunk::Reader`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T82_Reader {
    pub f0: T0_RefSlice,
}
const _: () = { rt::check_layout::<T82_Reader>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T82_Reader, f0) == 0); };

/// `generated_5515cc7a453fbe40<u8, u32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T84_generated_5515cc7a453fbe40 {
    pub f0: u8,
    pub f1: u32,
}
const _: () = { rt::check_layout::<T84_generated_5515cc7a453fbe40>(8, 4); assert!(core::mem::offset_of!(T84_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T84_generated_5515cc7a453fbe40, f1) == 4); };

/// `core::option::Option<generated_5515cc7a453fbe40<u8, u32>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T83_Option(rt::Blob<{ 4 }, { 3 }, false>);
const _: () = { rt::check_layout::<T83_Option>(12, 4); };

impl T83_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 4, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T84_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true);
        it
    }

}

impl rt::Enum for T83_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `generated_5515cc7a453fbe40<usize, non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T85_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T85_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T85_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T85_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `generated_5515cc7a453fbe40<usize, u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T86_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T86_generated_5515cc7a453fbe40>(16, 8); assert!(core::mem::offset_of!(T86_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T86_generated_5515cc7a453fbe40, f1) == 8); };

/// `generated_5515cc7a453fbe40<usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T87_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T87_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T87_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T87_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `core::option::Option<u32>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T88_Option(rt::Blob<{ 4 }, { 2 }, false>);
const _: () = { rt::check_layout::<T88_Option>(8, 4); };

impl T88_Option {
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

impl rt::Enum for T88_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::result::Result<raw_pointer, core::alloc::allocator::AllocError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T89_Result(rt::Blob<{ rt::pick(4, 8) }, { 2 }, true>);
const _: () = { rt::check_layout::<T89_Result>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T89_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T81_AllocError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T89_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::slot::Slot<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T90_Slot {
    pub f0: rt::Blob<{ 1 }, { 1 }, false>,
}
const _: () = { rt::check_layout::<T90_Slot>(1, 1); assert!(core::mem::offset_of!(T90_Slot, f0) == 0); };

/// `core::slice::MutSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T91_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T91_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T91_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T91_MutSlice, f1) == rt::pick(4, 8)); };

/// `generated_f8fa5e1c5000811a<alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T92_generated_f8fa5e1c5000811a {
    pub f0: T12_Vec,
}
const _: () = { rt::check_layout::<T92_generated_f8fa5e1c5000811a>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T92_generated_f8fa5e1c5000811a, f0) == 0); };

/// `generated_5515cc7a453fbe40<[u8; 277], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T93_generated_5515cc7a453fbe40 {
    pub f0: [u8; 277],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T93_generated_5515cc7a453fbe40>(rt::pick(284, 288), rt::pick(4, 8)); assert!(core::mem::offset_of!(T93_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T93_generated_5515cc7a453fbe40, f1) == 280); };

/// `core::option::Option<u8>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T94_Option(rt::Blob<{ 1 }, { 2 }, false>);
const _: () = { rt::check_layout::<T94_Option>(2, 1); };

impl T94_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T94_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::option::Option<()>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T95_Option(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T95_Option>(1, 1); };

impl T95_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: ()) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T95_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::option::Option<core::str::RefStr>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T96_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }, true>);
const _: () = { rt::check_layout::<T96_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T96_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T7_RefStr) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T96_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `generated_5515cc7a453fbe40<core::str::RefStr, kodecs_rtmp_wire::amf0::Value>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T97_generated_5515cc7a453fbe40 {
    pub f0: T7_RefStr,
    pub f1: T6_Value,
}
const _: () = { rt::check_layout::<T97_generated_5515cc7a453fbe40>(rt::pick(24, 48), 8); assert!(core::mem::offset_of!(T97_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T97_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `core::slice::RefSlice<core::slot::Slot<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T98_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T98_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T98_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T98_RefSlice, f1) == rt::pick(4, 8)); };

/// `alloc::alloc::Ledger`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T99_Ledger {
    pub f0: u8,
}
const _: () = { rt::check_layout::<T99_Ledger>(1, 1); assert!(core::mem::offset_of!(T99_Ledger, f0) == 0); };

/// `generated_5515cc7a453fbe40<u32, u32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T100_generated_5515cc7a453fbe40 {
    pub f0: u32,
    pub f1: u32,
}
const _: () = { rt::check_layout::<T100_generated_5515cc7a453fbe40>(8, 4); assert!(core::mem::offset_of!(T100_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T100_generated_5515cc7a453fbe40, f1) == 4); };

/// `generated_2ddfb47c19085556<[u8; 256], usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T101_generated_2ddfb47c19085556 {
    pub f0: [u8; 256],
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T101_generated_2ddfb47c19085556>(rt::pick(264, 272), rt::pick(4, 8)); assert!(core::mem::offset_of!(T101_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T101_generated_2ddfb47c19085556, f1) == 256); assert!(core::mem::offset_of!(T101_generated_2ddfb47c19085556, f2) == rt::pick(260, 264)); };

/// `generated_5515cc7a453fbe40<[u8; 11], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T102_generated_5515cc7a453fbe40 {
    pub f0: [u8; 11],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T102_generated_5515cc7a453fbe40>(rt::pick(16, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T102_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T102_generated_5515cc7a453fbe40, f1) == rt::pick(12, 16)); };

/// `generated_5515cc7a453fbe40<non_null, core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T103_generated_5515cc7a453fbe40 {
    pub f0: *mut u8,
    pub f1: T0_RefSlice,
}
const _: () = { rt::check_layout::<T103_generated_5515cc7a453fbe40>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T103_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T103_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `core::option::Option<generated_5515cc7a453fbe40<non_null, core::slice::RefSlice<u8>>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T104_Option(rt::Blob<{ rt::pick(4, 8) }, { 3 }, true>);
const _: () = { rt::check_layout::<T104_Option>(rt::pick(12, 24), rt::pick(4, 8)); };

impl T104_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T103_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T104_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::result::Result<(), core::alloc::allocator::AllocError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T105_Result(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T105_Result>(1, 1); };

impl T105_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: ()) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T81_AllocError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T105_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `generated_5515cc7a453fbe40<u32, u16>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T106_generated_5515cc7a453fbe40 {
    pub f0: u32,
    pub f1: u16,
}
const _: () = { rt::check_layout::<T106_generated_5515cc7a453fbe40>(8, 4); assert!(core::mem::offset_of!(T106_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T106_generated_5515cc7a453fbe40, f1) == 4); };

/// `simd [u8; 32]`
#[derive(Clone, Copy)]
#[repr(C, align(32))]
pub struct V107(pub [u8; 32]);
const _: () = { rt::check_layout::<V107>(32, 32); };

/// `simd [i8; 32]`
#[derive(Clone, Copy)]
#[repr(C, align(32))]
pub struct V108(pub [i8; 32]);
const _: () = { rt::check_layout::<V108>(32, 32); };

/// `generated_5515cc7a453fbe40<u64, u16>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T109_generated_5515cc7a453fbe40 {
    pub f0: u64,
    pub f1: u16,
}
const _: () = { rt::check_layout::<T109_generated_5515cc7a453fbe40>(16, 8); assert!(core::mem::offset_of!(T109_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T109_generated_5515cc7a453fbe40, f1) == 8); };

/// `alloc::vec::Header<core::slot::Slot<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T111_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T111_Header>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T111_Header, f0) == 0); assert!(core::mem::offset_of!(T111_Header, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T111_Header, f2) == rt::pick(8, 16)); };

/// `alloc::vec::Vec<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T110_Vec {
    pub f0: T111_Header,
    pub f1: T14_Global,
}
const _: () = { rt::check_layout::<T110_Vec>(rt::pick(12, 24), rt::pick(4, 8)); assert!(core::mem::offset_of!(T110_Vec, f0) == 0); assert!(core::mem::offset_of!(T110_Vec, f1) == rt::pick(12, 24)); };

/// `generated_5515cc7a453fbe40<core::slice::MutSlice<core::slot::Slot<u8>>, core::slice::MutSlice<core::slot::Slot<u8>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T112_generated_5515cc7a453fbe40 {
    pub f0: T77_MutSlice,
    pub f1: T77_MutSlice,
}
const _: () = { rt::check_layout::<T112_generated_5515cc7a453fbe40>(rt::pick(16, 32), rt::pick(4, 8)); assert!(core::mem::offset_of!(T112_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T112_generated_5515cc7a453fbe40, f1) == rt::pick(8, 16)); };

/// `generated_5515cc7a453fbe40<usize, bool>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T113_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T113_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T113_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T113_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `generated_2ddfb47c19085556<usize, usize, u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T114_generated_2ddfb47c19085556 {
    pub f0: usize,
    pub f1: usize,
    pub f2: u64,
}
const _: () = { rt::check_layout::<T114_generated_2ddfb47c19085556>(rt::pick(16, 24), 8); assert!(core::mem::offset_of!(T114_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T114_generated_2ddfb47c19085556, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T114_generated_2ddfb47c19085556, f2) == rt::pick(8, 16)); };

/// `kodecs_rtmp_wire::amf0::impl-Values-a::decode`
pub unsafe fn f0_decode(mut _0: T0_RefSlice) -> T1_Result {
    let mut _1: T1_Result;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: T0_RefSlice;
    let mut _5: T39_Reader;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: T0_RefSlice;
    let mut _9: T6_Value;
    let mut _10: T40_Result;
    let mut _11: *mut u8;
    let mut _12: T6_Value;
    let mut _13: T3_Amf0Error;
    let mut _14: T1_Result;
    let mut _15: T2_Values;
    let mut _16: T0_RefSlice;
    let mut _17: *mut u8;
    let mut _19: usize;
    let mut _20: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T39_Reader>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _19 = _0.f1;
        _17 = _0.f0;
        _4 = T0_RefSlice { f0: _17, f1: _19 };
        _5 = T39_Reader { f0: _4 };
        _2.cast::<T39_Reader>().write(_5);
        _3 = 0usize;
        'b0: {
            'l1: loop {
                _8 = _2.cast::<T0_RefSlice>().read();
                _7 = f41_is_empty(_8);
                _6 = !_7;
                if _6 {
                    _11 = _2;
                    _10 = f42_value(_11, 0usize);
                    _20 = rt::Enum::variant_of(&_10);
                    match _20 as u32 {
                        0 => {
                            _12 = rt::field::<_, T6_Value>(&_10, 0, 0);
                            _9 = _12;
                        }
                        1 => {
                            _13 = rt::field::<_, T3_Amf0Error>(&_10, 1, 1);
                            _14 = T1_Result::v1(_13);
                            return _14;
                        }
                        _ => {
                            rt::unreachable();
                        }
                    }
                    _3 = rt::Int::add(_3, 1usize);
                } else {
                    break 'b0;
                }
            }
        }
        _19 = _0.f1;
        _17 = _0.f0;
        _16 = T0_RefSlice { f0: _17, f1: _19 };
        _15 = T2_Values { f0: _16, f1: _3 };
        _1 = T1_Result::v0(_15);
    }
    return _1;
}

/// `kodecs_rtmp_wire::amf0::impl-Values-a::len`
pub unsafe fn f1_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    _1 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `kodecs_rtmp_wire::amf0::impl-Values-a::next`
pub unsafe fn f2_next(mut _0: *mut u8) -> T4_Result {
    let mut _1: T4_Result;
    let mut _2: *mut u8;
    let mut _3: T6_Value;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T4_Result;
    let mut _7: T5_Option;
    let mut _8: T0_RefSlice;
    let mut _9: T39_Reader;
    let mut _10: T40_Result;
    let mut _11: *mut u8;
    let mut _12: T6_Value;
    let mut _13: T3_Amf0Error;
    let mut _14: T4_Result;
    let mut _15: T0_RefSlice;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: T5_Option;
    let mut _19: *mut u8;
    let mut _21: usize;
    let mut _22: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T39_Reader>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _5 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
        _4 = _5 == 0usize;
        if _4 {
            _7 = T5_Option::v0();
            _6 = T4_Result::v0(_7);
            return _6;
        }
        _21 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _19 = rt::non_null(_0.cast::<*mut u8>().read());
        _8 = T0_RefSlice { f0: _19, f1: _21 };
        _9 = T39_Reader { f0: _8 };
        _2.cast::<T39_Reader>().write(_9);
        _11 = _2;
        _10 = f42_value(_11, 0usize);
        _22 = rt::Enum::variant_of(&_10);
        match _22 as u32 {
            0 => {
                _12 = rt::field::<_, T6_Value>(&_10, 0, 0);
                _3 = _12;
            }
            1 => {
                _13 = rt::field::<_, T3_Amf0Error>(&_10, 1, 1);
                _14 = T4_Result::v1(_13);
                return _14;
            }
            _ => {
                rt::unreachable();
            }
        }
        _21 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _19 = rt::non_null(_2.cast::<*mut u8>().read());
        _15 = T0_RefSlice { f0: _19, f1: _21 };
        _0.cast::<T0_RefSlice>().write(_15);
        _16 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
        _17 = rt::Int::sub(_16, 1usize);
        _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_17);
        _18 = T5_Option::v1(_3);
        _1 = T4_Result::v0(_18);
    }
    return _1;
}

/// `kodecs_rtmp_wire::amf0::impl-Properties-a::next`
pub unsafe fn f3_next(mut _0: *mut u8) -> T9_Result {
    let mut _1: T9_Result;
    let mut _2: *mut u8;
    let mut _3: T7_RefStr;
    let mut _4: T6_Value;
    let mut _5: bool;
    let mut _6: T0_RefSlice;
    let mut _7: T9_Result;
    let mut _8: T10_Option;
    let mut _9: T0_RefSlice;
    let mut _10: T39_Reader;
    let mut _11: T41_Result;
    let mut _12: *mut u8;
    let mut _13: T7_RefStr;
    let mut _14: T3_Amf0Error;
    let mut _15: T9_Result;
    let mut _16: T40_Result;
    let mut _17: *mut u8;
    let mut _18: T6_Value;
    let mut _19: T3_Amf0Error;
    let mut _20: T9_Result;
    let mut _21: T0_RefSlice;
    let mut _22: T10_Option;
    let mut _23: T11_Property;
    let mut _24: *mut u8;
    let mut _26: usize;
    let mut _27: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T39_Reader>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = _0.cast::<T0_RefSlice>().read();
        _5 = f41_is_empty(_6);
        if _5 {
            _8 = T10_Option::v0();
            _7 = T9_Result::v0(_8);
            return _7;
        }
        _26 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _24 = rt::non_null(_0.cast::<*mut u8>().read());
        _9 = T0_RefSlice { f0: _24, f1: _26 };
        _10 = T39_Reader { f0: _9 };
        _2.cast::<T39_Reader>().write(_10);
        _12 = _2;
        _11 = f43_string(_12);
        _27 = rt::Enum::variant_of(&_11);
        match _27 as u32 {
            0 => {
                _13 = rt::field::<_, T7_RefStr>(&_11, 0, 0);
                _3 = _13;
            }
            1 => {
                _14 = rt::field::<_, T3_Amf0Error>(&_11, 1, rt::pick(4, 8));
                _15 = T9_Result::v1(_14);
                return _15;
            }
            _ => {
                rt::unreachable();
            }
        }
        _17 = _2;
        _16 = f42_value(_17, 0usize);
        _27 = rt::Enum::variant_of(&_16);
        match _27 as u32 {
            0 => {
                _18 = rt::field::<_, T6_Value>(&_16, 0, 0);
                _4 = _18;
            }
            1 => {
                _19 = rt::field::<_, T3_Amf0Error>(&_16, 1, 1);
                _20 = T9_Result::v1(_19);
                return _20;
            }
            _ => {
                rt::unreachable();
            }
        }
        _26 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _24 = rt::non_null(_2.cast::<*mut u8>().read());
        _21 = T0_RefSlice { f0: _24, f1: _26 };
        _0.cast::<T0_RefSlice>().write(_21);
        _23 = T11_Property { f0: _3, f1: _4 };
        _22 = T10_Option::v1(_23);
        _1 = T9_Result::v0(_22);
    }
    return _1;
}

/// `kodecs_rtmp_wire::amf0::impl-Properties-a::get`
pub unsafe fn f4_get(mut _0: T8_Properties, mut _1: T7_RefStr) -> T4_Result {
    let mut _2: T4_Result;
    let mut _3: *mut u8;
    let mut _4: T5_Option;
    let mut _5: *mut u8;
    let mut _6: T9_Result;
    let mut _7: *mut u8;
    let mut _8: T7_RefStr;
    let mut _9: T6_Value;
    let mut _10: T10_Option;
    let mut _11: T3_Amf0Error;
    let mut _12: T4_Result;
    let mut _13: bool;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: T0_RefSlice;
    let mut _19: T0_RefSlice;
    let mut _20: T5_Option;
    let mut _24: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T8_Properties>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T8_Properties>().write(_0);
        _4 = T5_Option::v0();
        'b0: {
            'l1: loop {
                'b2: {
                    'b3: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T10_Option>::uninit();
                            _5 = (&raw mut storage).cast::<u8>();
                            _7 = _3;
                            _6 = f3_next(_7);
                            _24 = rt::Enum::variant_of(&_6);
                            match _24 as u32 {
                                0 => {
                                    _10 = rt::field::<_, T10_Option>(&_6, 0, 0);
                                    _5.cast::<T10_Option>().write(_10);
                                }
                                1 => {
                                    _11 = rt::field::<_, T3_Amf0Error>(&_6, 1, 0);
                                    _12 = T4_Result::v1(_11);
                                    return _12;
                                }
                                _ => {
                                    rt::unreachable();
                                }
                            }
                            _24 = <T10_Option as rt::Enum>::variant(_5, true);
                            match _24 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b3;
                                }
                            }
                            _8 = _5.cast::<T7_RefStr>().read();
                            _9 = _5.wrapping_add(rt::pick(8, 16)).cast::<T6_Value>().read();
                            {
                                let mut storage = core::mem::MaybeUninit::<T0_RefSlice>::uninit();
                                _15 = (&raw mut storage).cast::<u8>();
                                {
                                    let mut storage = core::mem::MaybeUninit::<T0_RefSlice>::uninit();
                                    _17 = (&raw mut storage).cast::<u8>();
                                    _18 = f44_as_bytes(_8);
                                    _15.cast::<T0_RefSlice>().write(_18);
                                    _14 = _15;
                                    _19 = f44_as_bytes(_1);
                                    _17.cast::<T0_RefSlice>().write(_19);
                                    _16 = _17;
                                    _13 = f45_eq(_14, _16);
                                }
                            }
                            if _13 {
                                _20 = T5_Option::v1(_9);
                                _4 = _20;
                            }
                        }
                        break 'b2;
                    }
                    break 'b0;
                }
            }
        }
        _2 = T4_Result::v0(_4);
    }
    return _2;
}

/// `kodecs_rtmp_wire::amf0::impl-Property-a::name`
pub unsafe fn f5_name(mut _0: *mut u8) -> T7_RefStr {
    let mut _1: T7_RefStr;
    _1 = _0.cast::<T7_RefStr>().read();
    return _1;
}

/// `kodecs_rtmp_wire::amf0::impl-Property-a::value`
pub unsafe fn f6_value(mut _0: *mut u8) -> T6_Value {
    let mut _1: T6_Value;
    _1 = _0.wrapping_add(rt::pick(8, 16)).cast::<T6_Value>().read();
    return _1;
}

/// `kodecs_rtmp_wire::amf0::encode`
pub unsafe fn f7_encode(mut _0: T6_Value, mut _1: usize, mut _2: *mut u8) -> T15_Result {
    let mut _3: T15_Result;
    let mut _4: u64;
    let mut _6: *mut u8;
    let mut _7: ();
    let mut _9: *mut u8;
    let mut _10: T0_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _15: [u8; 8];
    let mut _16: bool;
    let mut _18: *mut u8;
    let mut _19: ();
    let mut _21: *mut u8;
    let mut _22: u8;
    let mut _23: ();
    let mut _24: T7_RefStr;
    let mut _26: *mut u8;
    let mut _27: ();
    let mut _28: T15_Result;
    let mut _29: T7_RefStr;
    let mut _30: *mut u8;
    let mut _31: ();
    let mut _32: ();
    let mut _33: T16_EncodeError;
    let mut _34: T15_Result;
    let mut _36: *mut u8;
    let mut _37: ();
    let mut _39: *mut u8;
    let mut _40: ();
    let mut _41: T8_Properties;
    let mut _42: bool;
    let mut _43: T15_Result;
    let mut _44: T16_EncodeError;
    let mut _45: T3_Amf0Error;
    let mut _46: T15_Result;
    let mut _47: T8_Properties;
    let mut _48: *mut u8;
    let mut _49: T2_Values;
    let mut _50: bool;
    let mut _51: T15_Result;
    let mut _52: T16_EncodeError;
    let mut _53: T3_Amf0Error;
    let mut _54: T15_Result;
    let mut _55: T2_Values;
    let mut _56: *mut u8;
    let mut _59: usize;
    let mut _60: u32;
    _60 = rt::Enum::variant_of(&_0);
    match _60 as u32 {
        0 => {
            _4 = rt::field::<_, u64>(&_0, 0, 8);
            _6 = _2;
            _7 = f46_push(_6, 0u8);
            {
                let mut storage = core::mem::MaybeUninit::<[u8; 8]>::uninit();
                _13 = (&raw mut storage).cast::<u8>();
                _15 = f47_to_be_bytes(_4);
                _13.cast::<[u8; 8]>().write(_15);
                _12 = _13;
                _11 = _12;
                _59 = 8usize;
                _10 = T0_RefSlice { f0: _11, f1: _59 };
                _9 = _2;
                _14 = f48_extend_from_slice(_9, _10);
            }
        }
        1 => {
            _16 = rt::field::<_, bool>(&_0, 1, 1);
            _18 = _2;
            _19 = f46_push(_18, 1u8);
            if _16 {
                _22 = 1u8;
            } else {
                _22 = 0u8;
            }
            _21 = _2;
            _23 = f46_push(_21, _22);
        }
        2 => {
            _24 = rt::field::<_, T7_RefStr>(&_0, 2, rt::pick(4, 8));
            _26 = _2;
            _27 = f46_push(_26, 2u8);
            _29 = _24;
            _30 = _2;
            _28 = f49_encode_string(_29, _30);
            _60 = rt::Enum::variant_of(&_28);
            match _60 as u32 {
                0 => {
                    _31 = rt::field::<_, ()>(&_28, 0, 0);
                    _32 = _31;
                }
                1 => {
                    _33 = rt::field::<_, T16_EncodeError>(&_28, 1, 0);
                    _34 = T15_Result::v1(_33);
                    return _34;
                }
                _ => {
                    rt::unreachable();
                }
            }
        }
        5 => {
            _36 = _2;
            _37 = f46_push(_36, 5u8);
        }
        6 => {
            _39 = _2;
            _40 = f46_push(_39, 6u8);
        }
        3 => {
            _41 = rt::field::<_, T8_Properties>(&_0, 3, rt::pick(4, 8));
            _42 = _1 >= 64usize;
            if _42 {
                _45 = T3_Amf0Error::v0();
                _44 = T16_EncodeError::v1(_45);
                _43 = T15_Result::v1(_44);
                return _43;
            }
            _47 = _41;
            _48 = _2;
            _46 = f50_encode_object(_47, _1, _48);
            return _46;
        }
        4 => {
            _49 = rt::field::<_, T2_Values>(&_0, 4, rt::pick(4, 8));
            _50 = _1 >= 64usize;
            if _50 {
                _53 = T3_Amf0Error::v0();
                _52 = T16_EncodeError::v1(_53);
                _51 = T15_Result::v1(_52);
                return _51;
            }
            _55 = _49;
            _56 = _2;
            _54 = f51_encode_array(_55, _1, _56);
            return _54;
        }
        _ => {
            rt::unreachable();
        }
    }
    _3 = T15_Result::v0(());
    return _3;
}

/// `kodecs_rtmp_wire::handshake::impl-Handshake::new`
pub unsafe fn f8_new(mut _0: T17_Side, mut _1: T0_RefSlice) -> T18_Option {
    let mut _2: T18_Option;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T18_Option;
    let mut _7: T12_Vec;
    let mut _9: *mut u8;
    let mut _10: T0_RefSlice;
    let mut _11: ();
    let mut _12: T19_Handshake;
    let mut _13: T17_Side;
    let mut _14: T20_Stage;
    let mut _15: T12_Vec;
    let mut _16: T12_Vec;
    let mut _17: *mut u8;
    let mut _19: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T12_Vec>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _5 = f52_len(_1);
        _4 = _5 != 3064usize;
        if _4 {
            _6 = T18_Option::v0();
            return _6;
        }
        _7 = f53_with_capacity(3064usize);
        _3.cast::<T12_Vec>().write(_7);
        _19 = _1.f1;
        _17 = _1.f0;
        _10 = T0_RefSlice { f0: _17, f1: _19 };
        _9 = _3;
        _11 = f48_extend_from_slice(_9, _10);
        _13 = _0;
        _14 = T20_Stage::v0();
        _15 = f54_new();
        _16 = _3.cast::<T12_Vec>().read();
        _12 = T19_Handshake { f0: _13, f1: _14, f2: _15, f3: _16 };
        _2 = T18_Option::v1(_12);
    }
    return _2;
}

/// `kodecs_rtmp_wire::handshake::impl-Handshake::start`
pub unsafe fn f9_start(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: T20_Stage;
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _7: *mut u8;
    let mut _8: T0_RefSlice;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: [u8; 1536];
    let mut _17: usize;
    let mut _18: u32;
    'b0: {
        'b1: {
            _18 = <T20_Stage as rt::Enum>::variant(_0.wrapping_add(1), true);
            match _18 as u32 {
                0 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _2 = T20_Stage::v1();
            _0.wrapping_add(1).cast::<T20_Stage>().write(_2);
            _4 = _1;
            _5 = f46_push(_4, 3u8);
            {
                let mut storage = core::mem::MaybeUninit::<[u8; 1536]>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                _12 = _0;
                _14 = f55_packet1(_12);
                _11.cast::<[u8; 1536]>().write(_14);
                _10 = _11;
                _9 = _10;
                _17 = 1536usize;
                _8 = T0_RefSlice { f0: _9, f1: _17 };
                _7 = _1;
                _13 = f48_extend_from_slice(_7, _8);
            }
            break 'b0;
        }
    }
    return ();
}

/// `kodecs_rtmp_wire::handshake::impl-Handshake::process`
pub unsafe fn f10_process(mut _0: *mut u8, mut _1: T0_RefSlice, mut _2: *mut u8) -> T21_Result {
    let mut _3: T21_Result;
    let mut _4: T0_RefSlice;
    let mut _5: T21_Result;
    let mut _6: T22_HandshakeError;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: u8;
    let mut _10: T0_RefSlice;
    let mut _11: usize;
    let mut _12: T0_RefSlice;
    let mut _13: T0_RefSlice;
    let mut _14: bool;
    let mut _15: T20_Stage;
    let mut _16: T21_Result;
    let mut _17: T22_HandshakeError;
    let mut _18: T0_RefSlice;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _22: ();
    let mut _23: T21_Result;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: ();
    let mut _28: T20_Stage;
    let mut _30: *mut u8;
    let mut _31: T0_RefSlice;
    let mut _32: ();
    let mut _33: bool;
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _36: T21_Result;
    let mut _37: *mut u8;
    let mut _38: *mut u8;
    let mut _39: ();
    let mut _40: T12_Vec;
    let mut _42: *mut u8;
    let mut _43: T42_Location;
    let mut _44: T20_Stage;
    let mut _45: bool;
    let mut _46: usize;
    let mut _47: *mut u8;
    let mut _48: T21_Result;
    let mut _49: T12_Vec;
    let mut _51: *mut u8;
    let mut _52: T42_Location;
    let mut _53: T20_Stage;
    let mut _54: *mut u8;
    let mut _56: usize;
    let mut _57: u32;
    let mut _58: ();
    let mut _60: *mut u8;
    _4 = _1;
    'b0: {
        'b1: {
            _57 = <T20_Stage as rt::Enum>::variant(_0.wrapping_add(1), true);
            match _57 as u32 {
                4 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _6 = T22_HandshakeError::v1();
            _5 = T21_Result::v1(_6);
            return _5;
        }
    }
    'b2: {
        'b3: {
            'b4: {
                'b5: {
                    _57 = <T20_Stage as rt::Enum>::variant(_0.wrapping_add(1), true);
                    match _57 as u32 {
                        0 => {
                        }
                        _ => {
                            break 'b5;
                        }
                    }
                    break 'b4;
                }
                'b6: {
                    _57 = <T20_Stage as rt::Enum>::variant(_0.wrapping_add(1), true);
                    match _57 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    break 'b4;
                }
            }
            _8 = _4.f1;
            _7 = _8 >= 1usize;
            if _7 {
                _11 = 0usize;
                _56 = _4.f1;
                _54 = _4.f0;
                _56 = rt::Int::sub(_56, _11);
                _56 = rt::Int::sub(_56, 1usize);
                _60 = _54.wrapping_add(_11);
                _9 = _60.read();
                _12 = _4;
                _13 = f56_middle(_12, 1usize, 0usize);
                _10 = _13;
                _14 = _9 != 3u8;
                if _14 {
                    _15 = T20_Stage::v4();
                    _0.wrapping_add(1).cast::<T20_Stage>().write(_15);
                    _17 = T22_HandshakeError::v0();
                    _16 = T21_Result::v1(_17);
                    return _16;
                }
                _56 = _10.f1;
                _54 = _10.f0;
                _18 = T0_RefSlice { f0: _54, f1: _56 };
                _4 = _18;
            } else {
                _21 = _2;
                _20 = _0;
                _22 = f9_start(_20, _21);
                _23 = T21_Result::v0(false);
                return _23;
            }
            _26 = _2;
            _25 = _0;
            _27 = f9_start(_25, _26);
            _28 = T20_Stage::v2();
            _0.wrapping_add(1).cast::<T20_Stage>().write(_28);
            break 'b2;
        }
    }
    _56 = _4.f1;
    _54 = _4.f0;
    _31 = T0_RefSlice { f0: _54, f1: _56 };
    _30 = _0.wrapping_add(rt::pick(4, 8));
    _32 = f48_extend_from_slice(_30, _31);
    'b7: {
        'b8: {
            _57 = <T20_Stage as rt::Enum>::variant(_0.wrapping_add(1), true);
            match _57 as u32 {
                2 => {
                }
                _ => {
                    break 'b8;
                }
            }
            _35 = _0.wrapping_add(rt::pick(4, 8));
            _34 = f57_len(_35);
            _33 = _34 < 1536usize;
            if _33 {
                _36 = T21_Result::v0(false);
                return _36;
            }
            _37 = _0;
            _38 = _2;
            _39 = f58_answer(_37, _38);
            _42 = _0.wrapping_add(rt::pick(4, 8));
            _43 = T42_Location::v0();
            _40 = f59_split_off(_42, 1536usize, _43);
            _54 = _0.wrapping_add(rt::pick(4, 8));
            _58 = f60_drop(_54);
            _54.cast::<T12_Vec>().write(_40);
            _44 = T20_Stage::v3();
            _0.wrapping_add(1).cast::<T20_Stage>().write(_44);
            break 'b7;
        }
    }
    _47 = _0.wrapping_add(rt::pick(4, 8));
    _46 = f57_len(_47);
    _45 = _46 < 1536usize;
    if _45 {
        _48 = T21_Result::v0(false);
        return _48;
    }
    _51 = _0.wrapping_add(rt::pick(4, 8));
    _52 = T42_Location::v0();
    _49 = f59_split_off(_51, 1536usize, _52);
    _54 = _0.wrapping_add(rt::pick(4, 8));
    _58 = f60_drop(_54);
    _54.cast::<T12_Vec>().write(_49);
    _53 = T20_Stage::v4();
    _0.wrapping_add(1).cast::<T20_Stage>().write(_53);
    _3 = T21_Result::v0(true);
    return _3;
}

/// `kodecs_rtmp_wire::handshake::impl-Handshake::remaining`
pub unsafe fn f11_remaining(mut _0: *mut u8) -> T0_RefSlice {
    let mut _1: T0_RefSlice;
    let mut _2: T0_RefSlice;
    let mut _3: T0_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _7: usize;
    _4 = _0.wrapping_add(rt::pick(4, 8));
    _3 = f61_as_slice(_4);
    _7 = _3.f1;
    _5 = _3.f0;
    _2 = T0_RefSlice { f0: _5, f1: _7 };
    _7 = _2.f1;
    _5 = _2.f0;
    _1 = T0_RefSlice { f0: _5, f1: _7 };
    return _1;
}

/// `kodecs_rtmp_wire::chunk::impl-Decoder::new`
pub unsafe fn f12_new() -> T23_Decoder {
    let mut _0: T23_Decoder;
    let mut _1: T24_Stage;
    let mut _2: T25_Vec;
    let mut _3: T12_Vec;
    _1 = T24_Stage::v0();
    _2 = f62_new();
    _3 = f54_new();
    _0 = T23_Decoder { f0: 128usize, f1: _1, f2: _2, f3: 0usize, f4: 0usize, f5: _3, f6: 0usize };
    return _0;
}

/// `kodecs_rtmp_wire::chunk::impl-Decoder::next`
pub unsafe fn f13_next(mut _0: *mut u8, mut _1: T0_RefSlice) -> T27_Result {
    let mut _2: T27_Result;
    let mut _3: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T0_RefSlice;
    let mut _7: T27_Result;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _10: T24_Stage;
    let mut _11: T25_Vec;
    let mut _12: T12_Vec;
    let mut _13: *mut u8;
    let mut _15: usize;
    let mut _17: ();
    {
        let mut storage = core::mem::MaybeUninit::<T27_Result>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _15 = _1.f1;
        _13 = _1.f0;
        _6 = T0_RefSlice { f0: _13, f1: _15 };
        _5 = _0;
        _7 = f63_read(_5, _6);
        _3.cast::<T27_Result>().write(_7);
        _9 = _3;
        _8 = f64_is_err(_9);
        if _8 {
            _10 = T24_Stage::v2();
            _0.wrapping_add(rt::pick(4, 8)).cast::<T24_Stage>().write(_10);
            _11 = f62_new();
            _13 = _0.wrapping_add(rt::pick(8, 16));
            _17 = f65_drop(_13);
            _13.cast::<T25_Vec>().write(_11);
            _0.wrapping_add(rt::pick(24, 48)).cast::<usize>().write(0usize);
            _12 = f54_new();
            _13 = _0.wrapping_add(rt::pick(28, 56));
            _17 = f60_drop(_13);
            _13.cast::<T12_Vec>().write(_12);
            _0.wrapping_add(rt::pick(40, 80)).cast::<usize>().write(0usize);
        }
        _2 = _3.cast::<T27_Result>().read();
    }
    return _2;
}

/// `kodecs_rtmp_wire::chunk::impl-Decoder::set_max_chunk`
pub unsafe fn f14_set_max_chunk(mut _0: *mut u8, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _3 = _1 == 0usize;
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _4 = _1 > 2147483647usize;
                if _4 {
                } else {
                    break 'b1;
                }
            }
            return false;
        }
    }
    _0.cast::<usize>().write(_1);
    _2 = true;
    return _2;
}

/// `kodecs_rtmp_wire::chunk::impl-Decoder::max_chunk`
pub unsafe fn f15_max_chunk(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    _1 = _0.cast::<usize>().read();
    return _1;
}

/// `kodecs_rtmp_wire::chunk::impl-Decoder::abort`
pub unsafe fn f16_abort(mut _0: *mut u8, mut _1: u32) -> () {
    let mut _2: T46_Option;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T45_Option;
    let mut _6: T47_MutSlice;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T43_Assembly;
    let mut _12: usize;
    let mut _13: u32;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: *mut u8;
    let mut _18: usize;
    let mut _19: u32;
    let mut _20: ();
    let mut _22: *mut u8;
    'b0: {
        'b1: {
            _3 = _0.wrapping_add(rt::pick(8, 16));
            _2 = f66_find(_3, _1);
            _19 = rt::Enum::variant_of(&_2);
            match _19 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _4 = rt::field::<_, usize>(&_2, 1, rt::pick(4, 8));
            'b2: {
                'b3: {
                    {
                        let mut storage = core::mem::MaybeUninit::<T43_Assembly>::uninit();
                        _10 = (&raw mut storage).cast::<u8>();
                        _7 = _0.wrapping_add(rt::pick(8, 16));
                        _6 = f67_deref_mut(_7);
                        _8 = _4;
                        _18 = _6.f1;
                        _16 = _6.f0;
                        _18 = rt::Int::sub(_18, _8);
                        _18 = rt::Int::sub(_18, 1usize);
                        _22 = _16.cast::<T44_Stream>().wrapping_add(_8).cast::<u8>();
                        _9 = _22.wrapping_add(24);
                        _5 = f68_take(_9);
                        _19 = rt::Enum::variant_of(&_5);
                        match _19 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b3;
                            }
                        }
                        _11 = rt::field::<_, T43_Assembly>(&_5, 1, 0);
                        _10.cast::<T43_Assembly>().write(_11);
                        _13 = _10.wrapping_add(8).cast::<u32>().read();
                        _12 = _13 as usize;
                        _14 = _0.wrapping_add(rt::pick(24, 48)).cast::<usize>().read();
                        _15 = rt::Int::sub(_14, _12);
                        _0.wrapping_add(rt::pick(24, 48)).cast::<usize>().write(_15);
                        _16 = _10.wrapping_add(rt::pick(20, 24));
                        _20 = f60_drop(_16);
                    }
                    break 'b2;
                }
            }
            break 'b0;
        }
    }
    return ();
}

/// `kodecs_rtmp_wire::chunk::impl-Message::timestamp`
pub unsafe fn f17_timestamp(mut _0: *mut u8) -> u32 {
    let mut _1: u32;
    _1 = _0.cast::<u32>().read();
    return _1;
}

/// `kodecs_rtmp_wire::chunk::impl-Message::kind`
pub unsafe fn f18_kind(mut _0: *mut u8) -> u8 {
    let mut _1: u8;
    _1 = _0.wrapping_add(4).read();
    return _1;
}

/// `kodecs_rtmp_wire::chunk::impl-Message::stream`
pub unsafe fn f19_stream(mut _0: *mut u8) -> u32 {
    let mut _1: u32;
    _1 = _0.wrapping_add(8).cast::<u32>().read();
    return _1;
}

/// `kodecs_rtmp_wire::chunk::impl-Message::data`
pub unsafe fn f20_data(mut _0: *mut u8) -> T0_RefSlice {
    let mut _1: T0_RefSlice;
    let mut _2: T0_RefSlice;
    let mut _3: T0_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _7: usize;
    _4 = _0.wrapping_add(rt::pick(12, 16));
    _3 = f61_as_slice(_4);
    _7 = _3.f1;
    _5 = _3.f0;
    _2 = T0_RefSlice { f0: _5, f1: _7 };
    _7 = _2.f1;
    _5 = _2.f0;
    _1 = T0_RefSlice { f0: _5, f1: _7 };
    return _1;
}

/// `kodecs_rtmp_wire::serializer::impl-Outgoing-a::new`
pub unsafe fn f21_new(mut _0: u32, mut _1: u8, mut _2: u32, mut _3: T0_RefSlice) -> T31_Outgoing {
    let mut _4: T31_Outgoing;
    let mut _5: T0_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _3.f1;
    _6 = _3.f0;
    _5 = T0_RefSlice { f0: _6, f1: _8 };
    _4 = T31_Outgoing { f0: _0, f1: _1, f2: _2, f3: _5 };
    return _4;
}

/// `kodecs_rtmp_wire::serializer::impl-Options::new`
pub unsafe fn f22_new(mut _0: bool, mut _1: bool) -> T32_Options {
    let mut _2: T32_Options;
    _2 = T32_Options { f0: _0, f1: _1 };
    return _2;
}

/// `kodecs_rtmp_wire::serializer::impl-Encoder::new`
pub unsafe fn f23_new() -> T33_Encoder {
    let mut _0: T33_Encoder;
    let mut _1: [T34_Option; 5];
    let mut _2: T34_Option;
    _2 = T34_Option::v0();
    _1 = [_2; 5];
    _0 = T33_Encoder { f0: 128usize, f1: _1 };
    return _0;
}

/// `kodecs_rtmp_wire::serializer::impl-Encoder::set_max_chunk`
pub unsafe fn f24_set_max_chunk(mut _0: *mut u8, mut _1: u32, mut _2: u32, mut _3: *mut u8) -> bool {
    let mut _4: bool;
    let mut _5: T31_Outgoing;
    let mut _6: *mut u8;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: T0_RefSlice;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: [u8; 4];
    let mut _15: bool;
    let mut _16: bool;
    let mut _18: *mut u8;
    let mut _19: T31_Outgoing;
    let mut _20: T32_Options;
    let mut _21: *mut u8;
    let mut _22: usize;
    let mut _25: usize;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 4]>::uninit();
        _6 = (&raw mut storage).cast::<u8>();
        'b0: {
            'b1: {
                'b2: {
                    'b3: {
                        _7 = _1 == 0u32;
                        if _7 {
                        } else {
                            break 'b3;
                        }
                        break 'b2;
                    }
                    _9 = _1 as u64;
                    _10 = 2147483647usize as u64;
                    _8 = _9 > _10;
                    if _8 {
                    } else {
                        break 'b1;
                    }
                }
                return false;
            }
        }
        _14 = f69_to_be_bytes(_1);
        _6.cast::<[u8; 4]>().write(_14);
        _13 = _6;
        _12 = _13;
        _25 = 4usize;
        _11 = T0_RefSlice { f0: _12, f1: _25 };
        _5 = T31_Outgoing { f0: _2, f1: 1u8, f2: 0u32, f3: _11 };
        _19 = _5;
        _20 = T32_Options { f0: true, f1: false };
        _21 = _3;
        _18 = _0;
        _16 = f25_encode(_18, _19, _20, _21);
        _15 = !_16;
        if _15 {
            return false;
        }
        _22 = _1 as usize;
        _0.cast::<usize>().write(_22);
        _4 = true;
    }
    return _4;
}

/// `kodecs_rtmp_wire::serializer::impl-Encoder::encode`
pub unsafe fn f25_encode(mut _0: *mut u8, mut _1: T31_Outgoing, mut _2: T32_Options, mut _3: *mut u8) -> bool {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: u8;
    let mut _7: u8;
    let mut _8: T36_Header;
    let mut _9: T0_RefSlice;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: T0_RefSlice;
    let mut _13: u8;
    let mut _14: u8;
    let mut _15: T48_generated_5515cc7a453fbe40;
    let mut _16: *mut u8;
    let mut _17: T36_Header;
    let mut _18: *mut u8;
    let mut _19: ();
    let mut _20: T0_RefSlice;
    let mut _21: T0_RefSlice;
    let mut _22: T49_generated_5515cc7a453fbe40;
    let mut _23: T0_RefSlice;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: usize;
    let mut _28: *mut u8;
    let mut _29: T0_RefSlice;
    let mut _30: ();
    let mut _31: T0_RefSlice;
    let mut _32: bool;
    let mut _34: *mut u8;
    let mut _35: u8;
    let mut _36: u8;
    let mut _37: ();
    let mut _38: bool;
    let mut _39: u32;
    let mut _41: *mut u8;
    let mut _42: T0_RefSlice;
    let mut _43: *mut u8;
    let mut _44: *mut u8;
    let mut _45: *mut u8;
    let mut _46: ();
    let mut _47: u32;
    let mut _48: [u8; 4];
    let mut _49: T34_Option;
    let mut _50: T35_Previous;
    let mut _51: T36_Header;
    let mut _52: usize;
    let mut _53: bool;
    let mut _54: *mut u8;
    let mut _56: usize;
    let mut _60: *mut u8;
    _12 = _1.f3;
    _11 = f52_len(_12);
    _10 = _11 > 16777215usize;
    if _10 {
        return false;
    }
    _13 = _1.f1;
    _5 = f70_slot_of(_13);
    _14 = rt::exact!(_5, usize, u8);
    _6 = rt::Int::add(_14, 2u8);
    _16 = _0;
    _15 = f71_compress(_16, _5, _1, _2);
    _7 = _15.f0;
    _8 = _15.f1;
    _17 = _8;
    _18 = _3;
    _19 = f72_write(_7, _6, _17, _18);
    _9 = _1.f3;
    'b0: {
        'l1: loop {
            _23 = _9;
            _25 = f52_len(_9);
            _26 = _0.cast::<usize>().read();
            _24 = f73_min(_25, _26);
            _22 = f74_split_at(_23, _24);
            _20 = _22.f0;
            _21 = _22.f1;
            _56 = _20.f1;
            _54 = _20.f0;
            _29 = T0_RefSlice { f0: _54, f1: _56 };
            _28 = _3;
            _30 = f48_extend_from_slice(_28, _29);
            _56 = _21.f1;
            _54 = _21.f0;
            _31 = T0_RefSlice { f0: _54, f1: _56 };
            _9 = _31;
            _32 = f41_is_empty(_9);
            if _32 {
                break 'b0;
            }
            _36 = rt::Int::mul(3u8, 64u8);
            _35 = rt::Int::add(_36, _6);
            _34 = _3;
            _37 = f46_push(_34, _35);
            _39 = _8.f1;
            _38 = _39 >= 16777215u32;
            if _38 {
                {
                    let mut storage = core::mem::MaybeUninit::<[u8; 4]>::uninit();
                    _45 = (&raw mut storage).cast::<u8>();
                    _47 = _8.f1;
                    _48 = f69_to_be_bytes(_47);
                    _45.cast::<[u8; 4]>().write(_48);
                    _44 = _45;
                    _43 = _44;
                    _56 = 4usize;
                    _42 = T0_RefSlice { f0: _43, f1: _56 };
                    _41 = _3;
                    _46 = f48_extend_from_slice(_41, _42);
                }
            }
        }
    }
    _51 = _8;
    _53 = _2.f1;
    _50 = T35_Previous { f0: _51, f1: _53 };
    _49 = T34_Option::v1(_50);
    _52 = _5;
    _60 = _0.wrapping_add(rt::pick(4, 8)).cast::<T34_Option>().wrapping_add(_52).cast::<u8>();
    _60.cast::<T34_Option>().write(_49);
    _4 = true;
    return _4;
}

/// `kodecs_rtmp_wire::cases::amf0`
pub unsafe fn f26_amf0(mut _0: T0_RefSlice) -> T37_Trace {
    let mut _1: T37_Trace;
    let mut _2: *mut u8;
    let mut _3: T12_Vec;
    let mut _4: T1_Result;
    let mut _5: T0_RefSlice;
    let mut _6: T2_Values;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: T2_Values;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: T3_Amf0Error;
    let mut _13: T3_Amf0Error;
    let mut _14: *mut u8;
    let mut _15: ();
    let mut _16: T12_Vec;
    let mut _17: *mut u8;
    let mut _19: usize;
    let mut _20: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T12_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f54_new();
        _2.cast::<T12_Vec>().write(_3);
        _19 = _0.f1;
        _17 = _0.f0;
        _5 = T0_RefSlice { f0: _17, f1: _19 };
        _4 = f0_decode(_5);
        _20 = rt::Enum::variant_of(&_4);
        match _20 as u32 {
            0 => {
                _6 = rt::field::<_, T2_Values>(&_4, 0, 0);
                _7 = _2;
                _8 = f46_push(_7, 1u8);
                _9 = _6;
                _10 = _2;
                _11 = f75_put_values(_9, 0usize, _10);
            }
            1 => {
                _12 = rt::field::<_, T3_Amf0Error>(&_4, 1, rt::pick(4, 8));
                _13 = _12;
                _14 = _2;
                _15 = f76_put_error(_13, _14);
            }
            _ => {
                rt::unreachable();
            }
        }
        _16 = _2.cast::<T12_Vec>().read();
        _1 = T37_Trace { f0: _16 };
    }
    return _1;
}

/// `kodecs_rtmp_wire::cases::amf0_encoded`
pub unsafe fn f27_amf0_encoded(mut _0: T0_RefSlice) -> T38_Option {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T50_Option;
    let mut _5: T1_Result;
    let mut _6: T0_RefSlice;
    let mut _7: T2_Values;
    let mut _8: T38_Option;
    let mut _9: T12_Vec;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T4_Result;
    let mut _13: T6_Value;
    let mut _14: *mut u8;
    let mut _15: T6_Value;
    let mut _16: *mut u8;
    let mut _17: T15_Result;
    let mut _18: T38_Option;
    let mut _19: T38_Option;
    let mut _20: T37_Trace;
    let mut _21: T12_Vec;
    let mut _22: T38_Option;
    let mut _23: *mut u8;
    let mut _25: usize;
    let mut _26: u32;
    let mut _27: ();
    {
        let mut storage = core::mem::MaybeUninit::<T2_Values>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T12_Vec>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _25 = _0.f1;
            _23 = _0.f0;
            _6 = T0_RefSlice { f0: _23, f1: _25 };
            _5 = f0_decode(_6);
            _4 = f77_ok(_5);
            _26 = rt::Enum::variant_of(&_4);
            match _26 as u32 {
                1 => {
                    _7 = rt::field::<_, T2_Values>(&_4, 1, 0);
                    _2.cast::<T2_Values>().write(_7);
                }
                0 => {
                    _8 = T38_Option::v0();
                    return _8;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _9 = f54_new();
            _3.cast::<T12_Vec>().write(_9);
            'b0: {
                'l1: loop {
                    {
                        let mut storage = core::mem::MaybeUninit::<T4_Result>::uninit();
                        _10 = (&raw mut storage).cast::<u8>();
                        _11 = _2;
                        _12 = f2_next(_11);
                        _10.cast::<T4_Result>().write(_12);
                        _26 = <T4_Result as rt::Enum>::variant(_10, true);
                        match _26 as u32 {
                            0 => {
                                _26 = <T5_Option as rt::Enum>::variant(_10, true);
                                match _26 as u32 {
                                    1 => {
                                        _13 = _10.cast::<T6_Value>().read();
                                        {
                                            let mut storage = core::mem::MaybeUninit::<T15_Result>::uninit();
                                            _14 = (&raw mut storage).cast::<u8>();
                                            _15 = _13;
                                            _16 = _3;
                                            _17 = f7_encode(_15, 0usize, _16);
                                            _14.cast::<T15_Result>().write(_17);
                                            'b2: {
                                                'b3: {
                                                    _26 = <T15_Result as rt::Enum>::variant(_14, true);
                                                    match _26 as u32 {
                                                        0 => {
                                                            break 'b2;
                                                        }
                                                        1 => {
                                                            _26 = <T16_EncodeError as rt::Enum>::variant(_14, true);
                                                            match _26 as u32 {
                                                                0 => {
                                                                    break 'b3;
                                                                }
                                                                1 => {
                                                                    break 'b3;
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
                                                }
                                                _18 = T38_Option::v0();
                                                _23 = _3;
                                                _27 = f60_drop(_23);
                                                return _18;
                                            }
                                        }
                                    }
                                    0 => {
                                        _21 = _3.cast::<T12_Vec>().read();
                                        _20 = T37_Trace { f0: _21 };
                                        _19 = T38_Option::v1(_20);
                                        return _19;
                                    }
                                    _ => {
                                        rt::unreachable();
                                    }
                                }
                            }
                            1 => {
                                _22 = T38_Option::v0();
                                _23 = _3;
                                _27 = f60_drop(_23);
                                return _22;
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                }
            }
        }
    }
    rt::unreachable()
}

/// `kodecs_rtmp_wire::cases::handshake`
pub unsafe fn f28_handshake(mut _0: T0_RefSlice) -> T38_Option {
    let mut _1: T38_Option;
    let mut _2: u8;
    let mut _3: T0_RefSlice;
    let mut _4: u8;
    let mut _5: T0_RefSlice;
    let mut _6: T0_RefSlice;
    let mut _7: T0_RefSlice;
    let mut _8: T0_RefSlice;
    let mut _9: T17_Side;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T52_generated_5515cc7a453fbe40;
    let mut _14: T0_RefSlice;
    let mut _15: T52_generated_5515cc7a453fbe40;
    let mut _16: T0_RefSlice;
    let mut _17: T49_generated_5515cc7a453fbe40;
    let mut _18: T53_Option;
    let mut _19: T49_generated_5515cc7a453fbe40;
    let mut _20: T38_Option;
    let mut _21: T49_generated_5515cc7a453fbe40;
    let mut _22: T53_Option;
    let mut _23: T0_RefSlice;
    let mut _24: T49_generated_5515cc7a453fbe40;
    let mut _25: T38_Option;
    let mut _26: bool;
    let mut _27: u8;
    let mut _28: T18_Option;
    let mut _29: T17_Side;
    let mut _30: T0_RefSlice;
    let mut _31: T19_Handshake;
    let mut _32: T38_Option;
    let mut _33: T12_Vec;
    let mut _34: bool;
    let mut _35: u8;
    let mut _36: u8;
    let mut _38: *mut u8;
    let mut _39: *mut u8;
    let mut _40: ();
    let mut _41: T0_RefSlice;
    let mut _42: u32;
    let mut _43: T51_Pieces;
    let mut _44: T0_RefSlice;
    let mut _45: *mut u8;
    let mut _46: *mut u8;
    let mut _48: *mut u8;
    let mut _49: T0_RefSlice;
    let mut _50: *mut u8;
    let mut _51: T21_Result;
    let mut _52: bool;
    let mut _53: *mut u8;
    let mut _54: ();
    let mut _55: *mut u8;
    let mut _56: T0_RefSlice;
    let mut _57: T0_RefSlice;
    let mut _58: *mut u8;
    let mut _59: ();
    let mut _60: *mut u8;
    let mut _61: ();
    let mut _62: *mut u8;
    let mut _63: ();
    let mut _64: bool;
    let mut _65: T0_RefSlice;
    let mut _66: T37_Trace;
    let mut _67: T12_Vec;
    let mut _68: *mut u8;
    let mut _70: usize;
    let mut _71: u32;
    let mut _72: ();
    {
        let mut storage = core::mem::MaybeUninit::<T19_Handshake>::uninit();
        _10 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T12_Vec>::uninit();
            _11 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T51_Pieces>::uninit();
                _12 = (&raw mut storage).cast::<u8>();
                _70 = _0.f1;
                _68 = _0.f0;
                _14 = T0_RefSlice { f0: _68, f1: _70 };
                _13 = f78_split_byte(_14);
                _2 = _13.f0;
                _3 = _13.f1;
                _70 = _3.f1;
                _68 = _3.f0;
                _16 = T0_RefSlice { f0: _68, f1: _70 };
                _15 = f78_split_byte(_16);
                _4 = _15.f0;
                _5 = _15.f1;
                _18 = f79_split_at_checked(_5, 8usize);
                _71 = rt::Enum::variant_of(&_18);
                match _71 as u32 {
                    1 => {
                        _19 = rt::field::<_, T49_generated_5515cc7a453fbe40>(&_18, 1, 0);
                        _17 = _19;
                    }
                    0 => {
                        _20 = T38_Option::v0();
                        return _20;
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
                _6 = _17.f1;
                _23 = _6;
                _22 = f79_split_at_checked(_23, 3064usize);
                _71 = rt::Enum::variant_of(&_22);
                match _71 as u32 {
                    1 => {
                        _24 = rt::field::<_, T49_generated_5515cc7a453fbe40>(&_22, 1, 0);
                        _21 = _24;
                    }
                    0 => {
                        _25 = T38_Option::v0();
                        return _25;
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
                _7 = _21.f0;
                _8 = _21.f1;
                _27 = rt::Int::rem(_2, 2u8);
                _26 = _27 == 0u8;
                if _26 {
                    _9 = T17_Side::v0();
                } else {
                    _9 = T17_Side::v1();
                }
                _29 = _9;
                _70 = _7.f1;
                _68 = _7.f0;
                _30 = T0_RefSlice { f0: _68, f1: _70 };
                _28 = f8_new(_29, _30);
                _71 = rt::Enum::variant_of(&_28);
                match _71 as u32 {
                    1 => {
                        _31 = rt::field::<_, T19_Handshake>(&_28, 1, 0);
                        _10.cast::<T19_Handshake>().write(_31);
                    }
                    0 => {
                        _32 = T38_Option::v0();
                        return _32;
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
                _33 = f54_new();
                _11.cast::<T12_Vec>().write(_33);
                _36 = rt::Int::div(_2, 2u8);
                _35 = rt::Int::rem(_36, 2u8);
                _34 = _35 == 1u8;
                if _34 {
                    _39 = _11;
                    _38 = _10;
                    _40 = f9_start(_38, _39);
                }
                _70 = _8.f1;
                _68 = _8.f0;
                _41 = T0_RefSlice { f0: _68, f1: _70 };
                _42 = _4 as u32;
                _43 = T51_Pieces { f0: _41, f1: _42 };
                _12.cast::<T51_Pieces>().write(_43);
                'b0: {
                    'l1: loop {
                        _45 = _12;
                        _44 = f80_next(_45);
                        {
                            let mut storage = core::mem::MaybeUninit::<T21_Result>::uninit();
                            _46 = (&raw mut storage).cast::<u8>();
                            _70 = _44.f1;
                            _68 = _44.f0;
                            _49 = T0_RefSlice { f0: _68, f1: _70 };
                            _50 = _11;
                            _48 = _10;
                            _51 = f10_process(_48, _49, _50);
                            _46.cast::<T21_Result>().write(_51);
                            'b2: {
                                'b3: {
                                    _71 = <T21_Result as rt::Enum>::variant(_46, true);
                                    match _71 as u32 {
                                        0 => {
                                            _52 = _46.wrapping_add(1).cast::<bool>().read();
                                            if _52 {
                                                _53 = _11;
                                                _54 = f46_push(_53, 1u8);
                                                _55 = _11;
                                                _58 = _10;
                                                _57 = f11_remaining(_58);
                                                _70 = _57.f1;
                                                _68 = _57.f0;
                                                _56 = T0_RefSlice { f0: _68, f1: _70 };
                                                _59 = f81_put_bytes(_55, _56);
                                                break 'b0;
                                            } else {
                                                _60 = _11;
                                                _61 = f46_push(_60, 0u8);
                                                break 'b2;
                                            }
                                        }
                                        1 => {
                                            _71 = <T22_HandshakeError as rt::Enum>::variant(_46.wrapping_add(1), true);
                                            match _71 as u32 {
                                                0 => {
                                                    break 'b3;
                                                }
                                                1 => {
                                                    break 'b3;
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
                                }
                                _62 = _11;
                                _63 = f46_push(_62, 2u8);
                                break 'b0;
                            }
                        }
                        _65 = _12.cast::<T0_RefSlice>().read();
                        _64 = f41_is_empty(_65);
                        if _64 {
                            break 'b0;
                        }
                    }
                }
                _67 = _11.cast::<T12_Vec>().read();
                _66 = T37_Trace { f0: _67 };
                _1 = T38_Option::v1(_66);
                _68 = _10;
                _72 = f36_drop(_68);
            }
        }
    }
    return _1;
}

/// `kodecs_rtmp_wire::cases::chunks`
pub unsafe fn f29_chunks(mut _0: T0_RefSlice) -> T37_Trace {
    let mut _1: T37_Trace;
    let mut _2: u8;
    let mut _3: T0_RefSlice;
    let mut _4: *mut u8;
    let mut _5: T52_generated_5515cc7a453fbe40;
    let mut _6: T0_RefSlice;
    let mut _7: T12_Vec;
    let mut _8: T0_RefSlice;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: T12_Vec;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T12_Vec>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _14 = _0.f1;
        _12 = _0.f0;
        _6 = T0_RefSlice { f0: _12, f1: _14 };
        _5 = f78_split_byte(_6);
        _2 = _5.f0;
        _3 = _5.f1;
        _7 = f54_new();
        _4.cast::<T12_Vec>().write(_7);
        _14 = _3.f1;
        _12 = _3.f0;
        _8 = T0_RefSlice { f0: _12, f1: _14 };
        _9 = _4;
        _10 = f82_decode_chunks(_8, _2, _9);
        _11 = _4.cast::<T12_Vec>().read();
        _1 = T37_Trace { f0: _11 };
    }
    return _1;
}

/// `kodecs_rtmp_wire::cases::serializer`
pub unsafe fn f30_serializer(mut _0: T0_RefSlice) -> T37_Trace {
    let mut _1: T37_Trace;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: u32;
    let mut _6: T0_RefSlice;
    let mut _7: T12_Vec;
    let mut _8: T12_Vec;
    let mut _9: T33_Encoder;
    let mut _10: u8;
    let mut _11: u8;
    let mut _12: u8;
    let mut _13: u8;
    let mut _14: u8;
    let mut _15: u8;
    let mut _16: u8;
    let mut _17: u8;
    let mut _18: T0_RefSlice;
    let mut _19: bool;
    let mut _20: usize;
    let mut _21: usize;
    let mut _22: usize;
    let mut _23: usize;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: T0_RefSlice;
    let mut _29: T0_RefSlice;
    let mut _30: usize;
    let mut _31: u32;
    let mut _32: u8;
    let mut _33: *mut u8;
    let mut _34: T31_Outgoing;
    let mut _35: T32_Options;
    let mut _36: T0_RefSlice;
    let mut _37: u32;
    let mut _38: u32;
    let mut _39: u32;
    let mut _40: u32;
    let mut _41: u32;
    let mut _42: u8;
    let mut _43: u32;
    let mut _44: u32;
    let mut _45: u32;
    let mut _46: bool;
    let mut _47: u8;
    let mut _48: u32;
    let mut _49: u32;
    let mut _50: u32;
    let mut _51: u32;
    let mut _53: *mut u8;
    let mut _54: u8;
    let mut _55: bool;
    let mut _56: ();
    let mut _58: *mut u8;
    let mut _59: u32;
    let mut _60: *mut u8;
    let mut _61: u8;
    let mut _62: u8;
    let mut _63: u8;
    let mut _64: T12_Vec;
    let mut _65: u32;
    let mut _66: u32;
    let mut _67: u32;
    let mut _68: u32;
    let mut _69: bool;
    let mut _70: u32;
    let mut _71: u32;
    let mut _73: *mut u8;
    let mut _74: u8;
    let mut _75: u32;
    let mut _76: u32;
    let mut _77: u32;
    let mut _78: u32;
    let mut _79: ();
    let mut _80: u32;
    let mut _81: u32;
    let mut _82: u8;
    let mut _83: T0_RefSlice;
    let mut _84: *mut u8;
    let mut _85: *mut u8;
    let mut _86: bool;
    let mut _87: u8;
    let mut _88: bool;
    let mut _89: u8;
    let mut _90: u8;
    let mut _92: *mut u8;
    let mut _93: u8;
    let mut _94: bool;
    let mut _95: ();
    let mut _97: *mut u8;
    let mut _98: T31_Outgoing;
    let mut _99: T32_Options;
    let mut _100: *mut u8;
    let mut _101: *mut u8;
    let mut _102: T0_RefSlice;
    let mut _103: *mut u8;
    let mut _104: *mut u8;
    let mut _105: ();
    let mut _106: T0_RefSlice;
    let mut _107: *mut u8;
    let mut _108: *mut u8;
    let mut _109: *mut u8;
    let mut _110: ();
    let mut _111: T12_Vec;
    let mut _112: *mut u8;
    let mut _114: usize;
    let mut _116: ();
    let mut _118: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T12_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T12_Vec>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T33_Encoder>::uninit();
                _4 = (&raw mut storage).cast::<u8>();
                _7 = f54_new();
                _2.cast::<T12_Vec>().write(_7);
                _8 = f54_new();
                _3.cast::<T12_Vec>().write(_8);
                _9 = f23_new();
                _4.cast::<T33_Encoder>().write(_9);
                _5 = 0u32;
                _6 = _0;
                'b0: {
                    'l1: loop {
                        'b2: {
                            'b3: {
                                _30 = _6.f1;
                                _19 = _30 >= 8usize;
                                if _19 {
                                } else {
                                    break 'b3;
                                }
                                _20 = 0usize;
                                _114 = _6.f1;
                                _112 = _6.f0;
                                _114 = rt::Int::sub(_114, _20);
                                _114 = rt::Int::sub(_114, 1usize);
                                _118 = _112.wrapping_add(_20);
                                _10 = _118.read();
                                _21 = 1usize;
                                _114 = _6.f1;
                                _112 = _6.f0;
                                _114 = rt::Int::sub(_114, _21);
                                _114 = rt::Int::sub(_114, 1usize);
                                _118 = _112.wrapping_add(_21);
                                _11 = _118.read();
                                _22 = 2usize;
                                _114 = _6.f1;
                                _112 = _6.f0;
                                _114 = rt::Int::sub(_114, _22);
                                _114 = rt::Int::sub(_114, 1usize);
                                _118 = _112.wrapping_add(_22);
                                _12 = _118.read();
                                _23 = 3usize;
                                _114 = _6.f1;
                                _112 = _6.f0;
                                _114 = rt::Int::sub(_114, _23);
                                _114 = rt::Int::sub(_114, 1usize);
                                _118 = _112.wrapping_add(_23);
                                _13 = _118.read();
                                _24 = 4usize;
                                _114 = _6.f1;
                                _112 = _6.f0;
                                _114 = rt::Int::sub(_114, _24);
                                _114 = rt::Int::sub(_114, 1usize);
                                _118 = _112.wrapping_add(_24);
                                _14 = _118.read();
                                _25 = 5usize;
                                _114 = _6.f1;
                                _112 = _6.f0;
                                _114 = rt::Int::sub(_114, _25);
                                _114 = rt::Int::sub(_114, 1usize);
                                _118 = _112.wrapping_add(_25);
                                _15 = _118.read();
                                _26 = 6usize;
                                _114 = _6.f1;
                                _112 = _6.f0;
                                _114 = rt::Int::sub(_114, _26);
                                _114 = rt::Int::sub(_114, 1usize);
                                _118 = _112.wrapping_add(_26);
                                _16 = _118.read();
                                _27 = 7usize;
                                _114 = _6.f1;
                                _112 = _6.f0;
                                _114 = rt::Int::sub(_114, _27);
                                _114 = rt::Int::sub(_114, 1usize);
                                _118 = _112.wrapping_add(_27);
                                _17 = _118.read();
                                _28 = _6;
                                _29 = f56_middle(_28, 8usize, 0usize);
                                _18 = _29;
                                {
                                    let mut storage = core::mem::MaybeUninit::<T12_Vec>::uninit();
                                    _33 = (&raw mut storage).cast::<u8>();
                                    _114 = _18.f1;
                                    _112 = _18.f0;
                                    _36 = T0_RefSlice { f0: _112, f1: _114 };
                                    _6 = _36;
                                    _38 = _5;
                                    _40 = _15 as u32;
                                    _42 = rt::Int::rem(_16, 32u8);
                                    _41 = _42 as u32;
                                    _39 = f83_rotate_right(_40, _41);
                                    _37 = f84_wrapping_add(_38, _39);
                                    _5 = _37;
                                    _43 = _13 as u32;
                                    _45 = _14 as u32;
                                    _44 = rt::Int::mul(_45, 256u32);
                                    _31 = rt::Int::add(_43, _44);
                                    _47 = rt::Int::rem(_10, 16u8);
                                    _46 = _47 == 0u8;
                                    if _46 {
                                        _51 = _11 as u32;
                                        _50 = rt::Int::div(_51, 128u32);
                                        _49 = rt::Int::shl(_50, 31i32 as u64);
                                        _48 = _31 | _49;
                                        _59 = _5;
                                        _60 = _3;
                                        _58 = _4;
                                        _55 = f24_set_max_chunk(_58, _48, _59, _60);
                                        if _55 {
                                            _54 = 1u8;
                                        } else {
                                            _54 = 0u8;
                                        }
                                        _53 = _2;
                                        _56 = f46_push(_53, _54);
                                        continue 'l1;
                                    }
                                    _61 = rt::Int::div(_10, 16u8);
                                    _62 = _61;
                                    match _62 as u8 {
                                        0 | 1 | 2 | 3 => {
                                            _32 = 9u8;
                                        }
                                        4 | 5 | 6 | 7 => {
                                            _32 = 8u8;
                                        }
                                        8 | 9 => {
                                            _32 = 20u8;
                                        }
                                        10 => {
                                            _32 = 18u8;
                                        }
                                        11 => {
                                            _32 = 5u8;
                                        }
                                        _ => {
                                            _63 = _61;
                                            _32 = rt::Int::add(_63, 1u8);
                                        }
                                    }
                                    _64 = f54_new();
                                    _33.cast::<T12_Vec>().write(_64);
                                    _65 = 0u32;
                                    'b4: {
                                        'b5: {
                                            _66 = _65;
                                            _67 = rt::Int::rem(_31, 1024u32);
                                            'b6: {
                                                'b7: {
                                                    _68 = _67;
                                                    'b8: {
                                                        'l9: loop {
                                                            _69 = _66 < _68;
                                                            if _69 {
                                                                _70 = _66;
                                                                _71 = _66.wrapping_add(1u32);
                                                                _66 = _71;
                                                                _77 = _17 as u32;
                                                                _78 = rt::Int::mul(_70, 7u32);
                                                                _76 = rt::Int::add(_77, _78);
                                                                _75 = rt::Int::rem(_76, 256u32);
                                                                _74 = rt::exact!(_75, u32, u8);
                                                                _73 = _33;
                                                                _79 = f46_push(_73, _74);
                                                            } else {
                                                                break 'b8;
                                                            }
                                                        }
                                                    }
                                                    break 'b6;
                                                }
                                            }
                                            break 'b4;
                                        }
                                    }
                                    _80 = _5;
                                    _82 = rt::Int::rem(_12, 3u8);
                                    _81 = _82 as u32;
                                    _84 = _33;
                                    _85 = _84;
                                    _83 = f85_deref(_85);
                                    _34 = f21_new(_80, _32, _81, _83);
                                    _87 = rt::Int::rem(_11, 8u8);
                                    _86 = _87 == 0u8;
                                    _90 = rt::Int::div(_11, 8u8);
                                    _89 = rt::Int::rem(_90, 4u8);
                                    _88 = _89 == 0u8;
                                    _35 = f22_new(_86, _88);
                                    _98 = _34;
                                    _99 = _35;
                                    _100 = _3;
                                    _97 = _4;
                                    _94 = f25_encode(_97, _98, _99, _100);
                                    if _94 {
                                        _93 = 1u8;
                                    } else {
                                        _93 = 0u8;
                                    }
                                    _92 = _2;
                                    _95 = f46_push(_92, _93);
                                    _112 = _33;
                                    _116 = f60_drop(_112);
                                }
                                break 'b2;
                            }
                            break 'b0;
                        }
                    }
                }
                _101 = _2;
                _103 = _3;
                _104 = _103;
                _102 = f85_deref(_104);
                _105 = f81_put_bytes(_101, _102);
                _107 = _3;
                _108 = _107;
                _106 = f85_deref(_108);
                _109 = _2;
                _110 = f82_decode_chunks(_106, 0u8, _109);
                _111 = _2.cast::<T12_Vec>().read();
                _1 = T37_Trace { f0: _111 };
                _112 = _3;
                _116 = f60_drop(_112);
            }
        }
    }
    return _1;
}

/// `kodecs_rtmp_wire::cases::impl-Trace::bytes`
pub unsafe fn f31_bytes(mut _0: *mut u8) -> T0_RefSlice {
    let mut _1: T0_RefSlice;
    let mut _2: T0_RefSlice;
    let mut _3: T0_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _7: usize;
    _4 = _0;
    _3 = f61_as_slice(_4);
    _7 = _3.f1;
    _5 = _3.f0;
    _2 = T0_RefSlice { f0: _5, f1: _7 };
    _7 = _2.f1;
    _5 = _2.f0;
    _1 = T0_RefSlice { f0: _5, f1: _7 };
    return _1;
}

/// `kodecs_rtmp_wire::cases::amf0_cases`
pub unsafe fn f32_amf0_cases(mut _0: T0_RefSlice) -> u64 {
    let mut _1: u64;
    let mut _2: u64;
    let mut _3: T38_Option;
    let mut _4: T0_RefSlice;
    let mut _5: *mut u8;
    let mut _6: T37_Trace;
    let mut _7: T0_RefSlice;
    let mut _8: T0_RefSlice;
    let mut _9: *mut u8;
    let mut _10: u64;
    let mut _11: T0_RefSlice;
    let mut _12: T0_RefSlice;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T0_RefSlice;
    let mut _16: u64;
    let mut _17: T37_Trace;
    let mut _18: *mut u8;
    let mut _20: usize;
    let mut _21: u32;
    let mut _22: ();
    _20 = _0.f1;
    _18 = _0.f0;
    _4 = T0_RefSlice { f0: _18, f1: _20 };
    _3 = f27_amf0_encoded(_4);
    _21 = rt::Enum::variant_of(&_3);
    match _21 as u32 {
        1 => {
            {
                let mut storage = core::mem::MaybeUninit::<T37_Trace>::uninit();
                _5 = (&raw mut storage).cast::<u8>();
                _6 = rt::field::<_, T37_Trace>(&_3, 1, 0);
                _5.cast::<T37_Trace>().write(_6);
                _9 = _5;
                _8 = f31_bytes(_9);
                _20 = _8.f1;
                _18 = _8.f0;
                _7 = T0_RefSlice { f0: _18, f1: _20 };
                _2 = f86_hash(_7);
                _18 = _5;
                _22 = f40_drop(_18);
            }
        }
        0 => {
            _2 = 0u64;
        }
        _ => {
            rt::unreachable();
        }
    }
    {
        let mut storage = core::mem::MaybeUninit::<T37_Trace>::uninit();
        _14 = (&raw mut storage).cast::<u8>();
        _20 = _0.f1;
        _18 = _0.f0;
        _15 = T0_RefSlice { f0: _18, f1: _20 };
        _17 = f26_amf0(_15);
        _14.cast::<T37_Trace>().write(_17);
        _13 = _14;
        _12 = f31_bytes(_13);
        _20 = _12.f1;
        _18 = _12.f0;
        _11 = T0_RefSlice { f0: _18, f1: _20 };
        _10 = f86_hash(_11);
        _16 = f87_rotate_left(_2, 1u32);
        _1 = _10 ^ _16;
        _18 = _14;
        _22 = f40_drop(_18);
    }
    return _1;
}

/// `kodecs_rtmp_wire::cases::handshake_cases`
pub unsafe fn f33_handshake_cases(mut _0: T0_RefSlice) -> u64 {
    let mut _1: u64;
    let mut _2: T38_Option;
    let mut _3: T0_RefSlice;
    let mut _4: *mut u8;
    let mut _5: T37_Trace;
    let mut _6: T0_RefSlice;
    let mut _7: T0_RefSlice;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _11: usize;
    let mut _12: u32;
    let mut _13: ();
    _11 = _0.f1;
    _9 = _0.f0;
    _3 = T0_RefSlice { f0: _9, f1: _11 };
    _2 = f28_handshake(_3);
    _12 = rt::Enum::variant_of(&_2);
    match _12 as u32 {
        1 => {
            {
                let mut storage = core::mem::MaybeUninit::<T37_Trace>::uninit();
                _4 = (&raw mut storage).cast::<u8>();
                _5 = rt::field::<_, T37_Trace>(&_2, 1, 0);
                _4.cast::<T37_Trace>().write(_5);
                _8 = _4;
                _7 = f31_bytes(_8);
                _11 = _7.f1;
                _9 = _7.f0;
                _6 = T0_RefSlice { f0: _9, f1: _11 };
                _1 = f86_hash(_6);
                _9 = _4;
                _13 = f40_drop(_9);
            }
        }
        0 => {
            _1 = 0u64;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `kodecs_rtmp_wire::cases::chunks_cases`
pub unsafe fn f34_chunks_cases(mut _0: T0_RefSlice) -> u64 {
    let mut _1: u64;
    let mut _2: T0_RefSlice;
    let mut _3: T0_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T0_RefSlice;
    let mut _7: T37_Trace;
    let mut _8: *mut u8;
    let mut _10: usize;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T37_Trace>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _10 = _0.f1;
        _8 = _0.f0;
        _6 = T0_RefSlice { f0: _8, f1: _10 };
        _7 = f29_chunks(_6);
        _5.cast::<T37_Trace>().write(_7);
        _4 = _5;
        _3 = f31_bytes(_4);
        _10 = _3.f1;
        _8 = _3.f0;
        _2 = T0_RefSlice { f0: _8, f1: _10 };
        _1 = f86_hash(_2);
        _8 = _5;
        _12 = f40_drop(_8);
    }
    return _1;
}

/// `kodecs_rtmp_wire::cases::serializer_cases`
pub unsafe fn f35_serializer_cases(mut _0: T0_RefSlice) -> u64 {
    let mut _1: u64;
    let mut _2: T0_RefSlice;
    let mut _3: T0_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T0_RefSlice;
    let mut _7: T37_Trace;
    let mut _8: *mut u8;
    let mut _10: usize;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T37_Trace>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _10 = _0.f1;
        _8 = _0.f0;
        _6 = T0_RefSlice { f0: _8, f1: _10 };
        _7 = f30_serializer(_6);
        _5.cast::<T37_Trace>().write(_7);
        _4 = _5;
        _3 = f31_bytes(_4);
        _10 = _3.f1;
        _8 = _3.f0;
        _2 = T0_RefSlice { f0: _8, f1: _10 };
        _1 = f86_hash(_2);
        _8 = _5;
        _12 = f40_drop(_8);
    }
    return _1;
}

/// `kodecs_rtmp_wire::handshake::Handshake::impl-Drop::drop`
#[inline]
pub unsafe fn f36_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(rt::pick(4, 8));
    _5 = f60_drop(_1);
    _1 = _0.wrapping_add(rt::pick(16, 32));
    _5 = f60_drop(_1);
    return ();
}

/// `kodecs_rtmp_wire::chunk::Decoder::impl-Drop::drop`
#[inline]
pub unsafe fn f37_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(rt::pick(8, 16));
    _5 = f65_drop(_1);
    _1 = _0.wrapping_add(rt::pick(28, 56));
    _5 = f60_drop(_1);
    return ();
}

/// `kodecs_rtmp_wire::chunk::Message::impl-Drop::drop`
#[inline]
pub unsafe fn f38_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(rt::pick(12, 16));
    _5 = f60_drop(_1);
    return ();
}

/// `kodecs_rtmp_wire::serializer::Encoder::impl-Drop::drop`
#[inline]
pub unsafe fn f39_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `kodecs_rtmp_wire::cases::Trace::impl-Drop::drop`
#[inline]
pub unsafe fn f40_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f60_drop(_1);
    return ();
}

/// `core::slice::ends::impl-RefSlice-a-T::is_empty<u8>`
#[inline]
pub unsafe fn f41_is_empty(mut _0: T0_RefSlice) -> bool {
    let mut _1: bool;
    let mut _2: usize;
    _2 = f52_len(_0);
    _1 = _2 == 0usize;
    return _1;
}

/// `kodecs_rtmp_wire::amf0::impl-Reader-a::value`
pub unsafe fn f42_value(mut _0: *mut u8, mut _1: usize) -> T40_Result {
    let mut _3: u8;
    let mut _4: bool;
    let mut _5: T54_Result;
    let mut _6: *mut u8;
    let mut _7: u8;
    let mut _8: T3_Amf0Error;
    let mut _9: T40_Result;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: T40_Result;
    let mut _15: T3_Amf0Error;
    let mut _16: u8;
    let mut _17: T40_Result;
    let mut _18: T6_Value;
    let mut _19: u64;
    let mut _20: T55_Result;
    let mut _21: *mut u8;
    let mut _22: u64;
    let mut _23: T3_Amf0Error;
    let mut _24: T40_Result;
    let mut _25: T40_Result;
    let mut _26: T6_Value;
    let mut _27: bool;
    let mut _28: u8;
    let mut _29: T54_Result;
    let mut _30: *mut u8;
    let mut _31: u8;
    let mut _32: T3_Amf0Error;
    let mut _33: T40_Result;
    let mut _34: T40_Result;
    let mut _35: T6_Value;
    let mut _36: T7_RefStr;
    let mut _37: T41_Result;
    let mut _38: *mut u8;
    let mut _39: T7_RefStr;
    let mut _40: T3_Amf0Error;
    let mut _41: T40_Result;
    let mut _42: T40_Result;
    let mut _43: T6_Value;
    let mut _44: T40_Result;
    let mut _45: T6_Value;
    let mut _46: T40_Result;
    let mut _47: *mut u8;
    let mut _48: T0_RefSlice;
    let mut _49: T56_Result;
    let mut _50: *mut u8;
    let mut _51: T0_RefSlice;
    let mut _52: T3_Amf0Error;
    let mut _53: T40_Result;
    let mut _54: T40_Result;
    let mut _55: *mut u8;
    let mut _56: T40_Result;
    let mut _57: *mut u8;
    let mut _58: T40_Result;
    let mut _59: T3_Amf0Error;
    let mut _63: u32;
    _6 = _0;
    _5 = f88_byte(_6);
    _63 = rt::Enum::variant_of(&_5);
    match _63 as u32 {
        0 => {
            _7 = rt::field::<_, u8>(&_5, 0, 1);
            _3 = _7;
        }
        1 => {
            _8 = rt::field::<_, T3_Amf0Error>(&_5, 1, 0);
            _9 = T40_Result::v1(_8);
            return _9;
        }
        _ => {
            rt::unreachable();
        }
    }
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    'b4: {
                        'b5: {
                            _10 = _3 == 3u8;
                            if _10 {
                            } else {
                                break 'b5;
                            }
                            break 'b4;
                        }
                        _11 = _3 == 8u8;
                        if _11 {
                        } else {
                            break 'b3;
                        }
                    }
                    break 'b2;
                }
                _12 = _3 == 10u8;
                if _12 {
                } else {
                    break 'b1;
                }
            }
            _4 = true;
            break 'b0;
        }
        _4 = false;
    }
    'b6: {
        'b7: {
            if _4 {
            } else {
                break 'b7;
            }
            _13 = _1 >= 64usize;
            if _13 {
            } else {
                break 'b7;
            }
            _15 = T3_Amf0Error::v0();
            _14 = T40_Result::v1(_15);
            return _14;
        }
    }
    _16 = _3;
    match _16 as u8 {
        0 => {
            _21 = _0;
            _20 = f89_number(_21, 8usize);
            _63 = rt::Enum::variant_of(&_20);
            match _63 as u32 {
                0 => {
                    _22 = rt::field::<_, u64>(&_20, 0, 8);
                    _19 = _22;
                }
                1 => {
                    _23 = rt::field::<_, T3_Amf0Error>(&_20, 1, 1);
                    _24 = T40_Result::v1(_23);
                    return _24;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _18 = T6_Value::v0(_19);
            _17 = T40_Result::v0(_18);
            return _17;
        }
        1 => {
            _30 = _0;
            _29 = f88_byte(_30);
            _63 = rt::Enum::variant_of(&_29);
            match _63 as u32 {
                0 => {
                    _31 = rt::field::<_, u8>(&_29, 0, 1);
                    _28 = _31;
                }
                1 => {
                    _32 = rt::field::<_, T3_Amf0Error>(&_29, 1, 0);
                    _33 = T40_Result::v1(_32);
                    return _33;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _27 = _28 != 0u8;
            _26 = T6_Value::v1(_27);
            _25 = T40_Result::v0(_26);
            return _25;
        }
        2 => {
            _38 = _0;
            _37 = f43_string(_38);
            _63 = rt::Enum::variant_of(&_37);
            match _63 as u32 {
                0 => {
                    _39 = rt::field::<_, T7_RefStr>(&_37, 0, 0);
                    _36 = _39;
                }
                1 => {
                    _40 = rt::field::<_, T3_Amf0Error>(&_37, 1, rt::pick(4, 8));
                    _41 = T40_Result::v1(_40);
                    return _41;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _35 = T6_Value::v2(_36);
            _34 = T40_Result::v0(_35);
            return _34;
        }
        5 => {
            _43 = T6_Value::v5();
            _42 = T40_Result::v0(_43);
            return _42;
        }
        6 => {
            _45 = T6_Value::v6();
            _44 = T40_Result::v0(_45);
            return _44;
        }
        3 => {
            _47 = _0;
            _46 = f90_properties(_47, _1);
            return _46;
        }
        8 => {
            _50 = _0;
            _49 = f91_take(_50, 4usize);
            _63 = rt::Enum::variant_of(&_49);
            match _63 as u32 {
                0 => {
                    _51 = rt::field::<_, T0_RefSlice>(&_49, 0, 0);
                    _48 = _51;
                }
                1 => {
                    _52 = rt::field::<_, T3_Amf0Error>(&_49, 1, rt::pick(4, 8));
                    _53 = T40_Result::v1(_52);
                    return _53;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _55 = _0;
            _54 = f90_properties(_55, _1);
            return _54;
        }
        10 => {
            _57 = _0;
            _56 = f92_elements(_57, _1);
            return _56;
        }
        _ => {
            _59 = T3_Amf0Error::v1(_3);
            _58 = T40_Result::v1(_59);
            return _58;
        }
    }
    rt::unreachable()
}

/// `kodecs_rtmp_wire::amf0::impl-Reader-a::string`
pub unsafe fn f43_string(mut _0: *mut u8) -> T41_Result {
    let mut _1: T41_Result;
    let mut _2: usize;
    let mut _3: u64;
    let mut _4: T55_Result;
    let mut _5: *mut u8;
    let mut _6: u64;
    let mut _7: T3_Amf0Error;
    let mut _8: T41_Result;
    let mut _9: T57_Result;
    let mut _10: T0_RefSlice;
    let mut _11: T0_RefSlice;
    let mut _12: T56_Result;
    let mut _13: *mut u8;
    let mut _14: T0_RefSlice;
    let mut _15: T3_Amf0Error;
    let mut _16: T41_Result;
    let mut _17: T7_RefStr;
    let mut _18: T3_Amf0Error;
    let mut _19: *mut u8;
    let mut _21: usize;
    let mut _22: u32;
    _5 = _0;
    _4 = f89_number(_5, 2usize);
    _22 = rt::Enum::variant_of(&_4);
    match _22 as u32 {
        0 => {
            _6 = rt::field::<_, u64>(&_4, 0, 8);
            _3 = _6;
        }
        1 => {
            _7 = rt::field::<_, T3_Amf0Error>(&_4, 1, 1);
            _8 = T41_Result::v1(_7);
            return _8;
        }
        _ => {
            rt::unreachable();
        }
    }
    _2 = rt::exact!(_3, u64, usize);
    _13 = _0;
    _12 = f91_take(_13, _2);
    _22 = rt::Enum::variant_of(&_12);
    match _22 as u32 {
        0 => {
            _14 = rt::field::<_, T0_RefSlice>(&_12, 0, 0);
            _11 = _14;
        }
        1 => {
            _15 = rt::field::<_, T3_Amf0Error>(&_12, 1, rt::pick(4, 8));
            _16 = T41_Result::v1(_15);
            return _16;
        }
        _ => {
            rt::unreachable();
        }
    }
    _21 = _11.f1;
    _19 = _11.f0;
    _10 = T0_RefSlice { f0: _19, f1: _21 };
    _9 = f93_from_utf8(_10);
    _22 = rt::Enum::variant_of(&_9);
    match _22 as u32 {
        0 => {
            _17 = rt::field::<_, T7_RefStr>(&_9, 0, rt::pick(4, 8));
            _1 = T41_Result::v0(_17);
        }
        1 => {
            _18 = T3_Amf0Error::v3();
            _1 = T41_Result::v1(_18);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `core::str::impl-RefStr-a::as_bytes`
#[inline]
pub unsafe fn f44_as_bytes(mut _0: T7_RefStr) -> T0_RefSlice {
    let mut _1: *mut u8;
    let mut _2: T0_RefSlice;
    let mut _3: T0_RefSlice;
    let mut _4: *mut u8;
    let mut _6: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T7_RefStr>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T7_RefStr>().write(_0);
        _6 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _4 = rt::non_null(_1.cast::<*mut u8>().read());
        _3 = T0_RefSlice { f0: _4, f1: _6 };
        _6 = _3.f1;
        _4 = _3.f0;
        _2 = T0_RefSlice { f0: _4, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `core::cmp::impl-PartialEq-for-A-2::eq<u8, impl core::cmp::scalars::impl-PartialEq-for-u8>`
pub unsafe fn f45_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: T0_RefSlice;
    let mut _4: T0_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = rt::non_null(_0.cast::<*mut u8>().read());
    _3 = T0_RefSlice { f0: _5, f1: _7 };
    _7 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = rt::non_null(_1.cast::<*mut u8>().read());
    _4 = T0_RefSlice { f0: _5, f1: _7 };
    _2 = f94_are_equal(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::push<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f46_push(mut _0: *mut u8, mut _1: u8) -> () {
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
        _8 = size_of::<u8>();
        _7 = f95_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f96_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f97_slot(_13, _4);
    _12.write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `core::num::bytes::impl-u64::to_be_bytes`
#[inline]
pub unsafe fn f47_to_be_bytes(mut _0: u64) -> [u8; 8] {
    let mut _1: [u8; 8];
    let mut _2: u64;
    _2 = f98_swap_bytes(_0);
    _1 = f99_to_le_bytes(_2);
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f48_extend_from_slice(mut _0: *mut u8, mut _1: T0_RefSlice) -> () {
    let mut _2: bool;
    let mut _4: *mut u8;
    let mut _5: T59_closure_1;
    let mut _6: ();
    let mut _8: *mut u8;
    let mut _9: T0_RefSlice;
    let mut _10: ();
    let mut _11: *mut u8;
    let mut _13: usize;
    _2 = f100_clones_in_bulk();
    if _2 {
        _5 = T59_closure_1 { f0: _1 };
        _4 = _0;
        _6 = f101_replace_with(_4, _5);
    } else {
        _13 = _1.f1;
        _11 = _1.f0;
        _9 = T0_RefSlice { f0: _11, f1: _13 };
        _8 = _0;
        _10 = f102_append_clones(_8, _9);
    }
    return ();
}

/// `kodecs_rtmp_wire::amf0::encode_string`
pub unsafe fn f49_encode_string(mut _0: T7_RefStr, mut _1: *mut u8) -> T15_Result {
    let mut _2: T15_Result;
    let mut _3: T60_Result;
    let mut _4: usize;
    let mut _5: u16;
    let mut _7: *mut u8;
    let mut _8: T0_RefSlice;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: [u8; 2];
    let mut _15: *mut u8;
    let mut _16: T0_RefSlice;
    let mut _17: T0_RefSlice;
    let mut _18: ();
    let mut _19: T16_EncodeError;
    let mut _20: *mut u8;
    let mut _22: usize;
    let mut _23: u32;
    _4 = f103_len(_0);
    _3 = f104_try_from(_4);
    _23 = rt::Enum::variant_of(&_3);
    match _23 as u32 {
        0 => {
            _5 = rt::field::<_, u16>(&_3, 0, 2);
            {
                let mut storage = core::mem::MaybeUninit::<[u8; 2]>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                _13 = f105_to_be_bytes(_5);
                _11.cast::<[u8; 2]>().write(_13);
                _10 = _11;
                _9 = _10;
                _22 = 2usize;
                _8 = T0_RefSlice { f0: _9, f1: _22 };
                _7 = _1;
                _12 = f48_extend_from_slice(_7, _8);
            }
            _17 = f44_as_bytes(_0);
            _22 = _17.f1;
            _20 = _17.f0;
            _16 = T0_RefSlice { f0: _20, f1: _22 };
            _15 = _1;
            _18 = f48_extend_from_slice(_15, _16);
            _2 = T15_Result::v0(());
        }
        1 => {
            _19 = T16_EncodeError::v0();
            _2 = T15_Result::v1(_19);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `kodecs_rtmp_wire::amf0::encode_object`
pub unsafe fn f50_encode_object(mut _0: T8_Properties, mut _1: usize, mut _2: *mut u8) -> T15_Result {
    let mut _3: T15_Result;
    let mut _4: *mut u8;
    let mut _6: *mut u8;
    let mut _7: ();
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T9_Result;
    let mut _11: T7_RefStr;
    let mut _12: T6_Value;
    let mut _13: T15_Result;
    let mut _14: T7_RefStr;
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _17: ();
    let mut _18: T16_EncodeError;
    let mut _19: T15_Result;
    let mut _20: T15_Result;
    let mut _21: T6_Value;
    let mut _22: usize;
    let mut _23: *mut u8;
    let mut _24: ();
    let mut _25: ();
    let mut _26: T16_EncodeError;
    let mut _27: T15_Result;
    let mut _28: T3_Amf0Error;
    let mut _29: T15_Result;
    let mut _30: T16_EncodeError;
    let mut _32: *mut u8;
    let mut _33: T0_RefSlice;
    let mut _34: *mut u8;
    let mut _35: *mut u8;
    let mut _36: *mut u8;
    let mut _37: ();
    let mut _40: usize;
    let mut _41: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T8_Properties>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _6 = _2;
        _7 = f46_push(_6, 3u8);
        _4.cast::<T8_Properties>().write(_0);
        'b0: {
            'l1: loop {
                {
                    let mut storage = core::mem::MaybeUninit::<T9_Result>::uninit();
                    _8 = (&raw mut storage).cast::<u8>();
                    _9 = _4;
                    _10 = f3_next(_9);
                    _8.cast::<T9_Result>().write(_10);
                    _41 = <T9_Result as rt::Enum>::variant(_8, true);
                    match _41 as u32 {
                        0 => {
                            _41 = <T10_Option as rt::Enum>::variant(_8, true);
                            match _41 as u32 {
                                1 => {
                                    _11 = _8.cast::<T7_RefStr>().read();
                                    _12 = _8.wrapping_add(rt::pick(8, 16)).cast::<T6_Value>().read();
                                    _14 = _11;
                                    _15 = _2;
                                    _13 = f49_encode_string(_14, _15);
                                    _41 = rt::Enum::variant_of(&_13);
                                    match _41 as u32 {
                                        0 => {
                                            _16 = rt::field::<_, ()>(&_13, 0, 0);
                                            _17 = _16;
                                        }
                                        1 => {
                                            _18 = rt::field::<_, T16_EncodeError>(&_13, 1, 0);
                                            _19 = T15_Result::v1(_18);
                                            return _19;
                                        }
                                        _ => {
                                            rt::unreachable();
                                        }
                                    }
                                    _21 = _12;
                                    _22 = rt::Int::add(_1, 1usize);
                                    _23 = _2;
                                    _20 = f7_encode(_21, _22, _23);
                                    _41 = rt::Enum::variant_of(&_20);
                                    match _41 as u32 {
                                        0 => {
                                            _24 = rt::field::<_, ()>(&_20, 0, 0);
                                            _25 = _24;
                                        }
                                        1 => {
                                            _26 = rt::field::<_, T16_EncodeError>(&_20, 1, 0);
                                            _27 = T15_Result::v1(_26);
                                            return _27;
                                        }
                                        _ => {
                                            rt::unreachable();
                                        }
                                    }
                                }
                                0 => {
                                    break 'b0;
                                }
                                _ => {
                                    rt::unreachable();
                                }
                            }
                        }
                        1 => {
                            _28 = _8.cast::<T3_Amf0Error>().read();
                            _30 = T16_EncodeError::v1(_28);
                            _29 = T15_Result::v1(_30);
                            return _29;
                        }
                        _ => {
                            rt::unreachable();
                        }
                    }
                }
            }
        }
        _36 = S0_promoted_0.get();
        _35 = _36;
        _34 = _35;
        _40 = 3usize;
        _33 = T0_RefSlice { f0: _34, f1: _40 };
        _32 = _2;
        _37 = f48_extend_from_slice(_32, _33);
        _3 = T15_Result::v0(());
    }
    return _3;
}

/// `kodecs_rtmp_wire::amf0::encode_array`
pub unsafe fn f51_encode_array(mut _0: T2_Values, mut _1: usize, mut _2: *mut u8) -> T15_Result {
    let mut _4: u32;
    let mut _5: *mut u8;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: T63_Result;
    let mut _10: usize;
    let mut _12: *mut u8;
    let mut _13: T0_RefSlice;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: [u8; 4];
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: T4_Result;
    let mut _22: T6_Value;
    let mut _23: T15_Result;
    let mut _24: T6_Value;
    let mut _25: usize;
    let mut _26: *mut u8;
    let mut _27: ();
    let mut _28: ();
    let mut _29: T16_EncodeError;
    let mut _30: T15_Result;
    let mut _31: T15_Result;
    let mut _32: T3_Amf0Error;
    let mut _33: T15_Result;
    let mut _34: T16_EncodeError;
    let mut _37: usize;
    let mut _38: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T2_Values>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _7 = _2;
        _8 = f46_push(_7, 10u8);
        _10 = _0.f1;
        _9 = f106_try_from(_10);
        _4 = f107_unwrap_or(_9, 4294967295u32);
        {
            let mut storage = core::mem::MaybeUninit::<[u8; 4]>::uninit();
            _16 = (&raw mut storage).cast::<u8>();
            _18 = f69_to_be_bytes(_4);
            _16.cast::<[u8; 4]>().write(_18);
            _15 = _16;
            _14 = _15;
            _37 = 4usize;
            _13 = T0_RefSlice { f0: _14, f1: _37 };
            _12 = _2;
            _17 = f48_extend_from_slice(_12, _13);
        }
        _5.cast::<T2_Values>().write(_0);
        'b0: {
            'l1: loop {
                {
                    let mut storage = core::mem::MaybeUninit::<T4_Result>::uninit();
                    _19 = (&raw mut storage).cast::<u8>();
                    _20 = _5;
                    _21 = f2_next(_20);
                    _19.cast::<T4_Result>().write(_21);
                    _38 = <T4_Result as rt::Enum>::variant(_19, true);
                    match _38 as u32 {
                        0 => {
                            _38 = <T5_Option as rt::Enum>::variant(_19, true);
                            match _38 as u32 {
                                1 => {
                                    _22 = _19.cast::<T6_Value>().read();
                                    _24 = _22;
                                    _25 = rt::Int::add(_1, 1usize);
                                    _26 = _2;
                                    _23 = f7_encode(_24, _25, _26);
                                    _38 = rt::Enum::variant_of(&_23);
                                    match _38 as u32 {
                                        0 => {
                                            _27 = rt::field::<_, ()>(&_23, 0, 0);
                                            _28 = _27;
                                        }
                                        1 => {
                                            _29 = rt::field::<_, T16_EncodeError>(&_23, 1, 0);
                                            _30 = T15_Result::v1(_29);
                                            return _30;
                                        }
                                        _ => {
                                            rt::unreachable();
                                        }
                                    }
                                }
                                0 => {
                                    _31 = T15_Result::v0(());
                                    return _31;
                                }
                                _ => {
                                    rt::unreachable();
                                }
                            }
                        }
                        1 => {
                            _32 = _19.wrapping_add(1).cast::<T3_Amf0Error>().read();
                            _34 = T16_EncodeError::v1(_32);
                            _33 = T15_Result::v1(_34);
                            return _33;
                        }
                        _ => {
                            rt::unreachable();
                        }
                    }
                }
            }
        }
    }
    rt::unreachable()
}

/// `core::slice::impl-RefSlice-a-T-3::len<u8>`
#[inline]
pub unsafe fn f52_len(mut _0: T0_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `alloc::vec::impl-Vec-T::with_capacity<u8>`
#[inline]
pub unsafe fn f53_with_capacity(mut _0: usize) -> T12_Vec {
    let mut _1: T12_Vec;
    let mut _2: T13_Header;
    let mut _3: *mut u8;
    let mut _4: T14_Global;
    _3 = f108_allocate(_0);
    _2 = T13_Header { f0: _3, f1: _0, f2: 0usize };
    _4 = T14_Global {  };
    _1 = T12_Vec { f0: _2, f1: _4 };
    return _1;
}

/// `alloc::vec::impl-Vec-T::new<u8>`
#[inline]
pub unsafe fn f54_new() -> T12_Vec {
    let mut _0: T12_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T13_Header;
    let mut _6: T14_Global;
    _1 = f109_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T13_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T14_Global {  };
    _0 = T12_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `kodecs_rtmp_wire::handshake::impl-Handshake::packet1`
pub unsafe fn f55_packet1(mut _0: *mut u8) -> [u8; 1536] {
    let mut _1: [u8; 1536];
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: [u8; 1536];
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: bool;
    let mut _12: usize;
    let mut _13: u8;
    let mut _14: T0_RefSlice;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: T0_RefSlice;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: T0_RefSlice;
    let mut _22: *mut u8;
    let mut _23: *mut u8;
    let mut _24: T17_Side;
    let mut _25: T0_RefSlice;
    let mut _26: T0_RefSlice;
    let mut _27: T0_RefSlice;
    let mut _28: *mut u8;
    let mut _29: T64_RangeTo;
    let mut _30: T0_RefSlice;
    let mut _31: T0_RefSlice;
    let mut _32: T0_RefSlice;
    let mut _33: *mut u8;
    let mut _34: T65_RangeFrom;
    let mut _35: usize;
    let mut _36: [u8; 32];
    let mut _37: bool;
    let mut _38: usize;
    let mut _39: u8;
    let mut _40: usize;
    let mut _41: usize;
    let mut _42: *mut u8;
    let mut _44: usize;
    let mut _45: u32;
    let mut _48: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 1536]>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<[u8; 32]>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            _7 = [0u8; 1536];
            _2.cast::<[u8; 1536]>().write(_7);
            _8 = 4usize;
            _48 = _2.wrapping_add(_8);
            _48.write(128u8);
            _9 = 6usize;
            _48 = _2.wrapping_add(_9);
            _48.write(7u8);
            _10 = 7usize;
            _48 = _2.wrapping_add(_10);
            _48.write(2u8);
            _3 = 8usize;
            'b0: {
                'l1: loop {
                    _12 = _3;
                    _11 = _12 < 1536usize;
                    if _11 {
                        _15 = _0.wrapping_add(rt::pick(16, 32));
                        _14 = f85_deref(_15);
                        _16 = rt::Int::sub(_3, 8usize);
                        _44 = _14.f1;
                        _42 = _14.f0;
                        _44 = rt::Int::sub(_44, _16);
                        _44 = rt::Int::sub(_44, 1usize);
                        _48 = _42.wrapping_add(_16);
                        _13 = _48.read();
                        _17 = _3;
                        _48 = _2.wrapping_add(_17);
                        _48.write(_13);
                        _3 = rt::Int::add(_3, 1usize);
                    } else {
                        break 'b0;
                    }
                }
            }
            _45 = <T17_Side as rt::Enum>::variant(_0, true);
            match _45 as u32 {
                0 => {
                    _20 = _2;
                    _19 = _20;
                    _44 = 1536usize;
                    _18 = T0_RefSlice { f0: _19, f1: _44 };
                    _4 = f110_server_offset(_18);
                }
                1 => {
                    _23 = _2;
                    _22 = _23;
                    _44 = 1536usize;
                    _21 = T0_RefSlice { f0: _22, f1: _44 };
                    _4 = f111_client_offset(_21);
                }
                _ => {
                    rt::unreachable();
                }
            }
            _24 = _0.cast::<T17_Side>().read();
            _28 = _2;
            _44 = 1536usize;
            _27 = T0_RefSlice { f0: _28, f1: _44 };
            _29 = T64_RangeTo { f0: _4 };
            _26 = f112_index(_29, _27);
            _44 = _26.f1;
            _42 = _26.f0;
            _25 = T0_RefSlice { f0: _42, f1: _44 };
            _33 = _2;
            _44 = 1536usize;
            _32 = T0_RefSlice { f0: _33, f1: _44 };
            _35 = rt::Int::add(_4, 32usize);
            _34 = T65_RangeFrom { f0: _35 };
            _31 = f113_index(_34, _32);
            _44 = _31.f1;
            _42 = _31.f0;
            _30 = T0_RefSlice { f0: _42, f1: _44 };
            _36 = f114_sign(_24, _25, _30);
            _5.cast::<[u8; 32]>().write(_36);
            _6 = 0usize;
            'b2: {
                'l3: loop {
                    _38 = _6;
                    _37 = _38 < 32usize;
                    if _37 {
                        _40 = _6;
                        _48 = _5.wrapping_add(_40);
                        _39 = _48.read();
                        _41 = rt::Int::add(_4, _6);
                        _48 = _2.wrapping_add(_41);
                        _48.write(_39);
                        _6 = rt::Int::add(_6, 1usize);
                    } else {
                        break 'b2;
                    }
                }
            }
            _1 = _2.cast::<[u8; 1536]>().read();
        }
    }
    return _1;
}

/// `core::slice::patterns::middle<u8>`
#[inline]
pub unsafe fn f56_middle(mut _0: T0_RefSlice, mut _1: usize, mut _2: usize) -> T0_RefSlice {
    let mut _3: T0_RefSlice;
    let mut _4: T0_RefSlice;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: T0_RefSlice;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: *mut u8;
    let mut _20: usize;
    _5 = _0.f0;
    _6 = _0.f1;
    _7 = _5;
    _11 = _7.addr();
    _13 = size_of::<u8>();
    _12 = rt::Int::mul(_1, _13);
    _10 = rt::Int::add(_11, _12);
    _9 = _7.with_addr(_10);
    _8 = _9;
    _15 = _8;
    _17 = rt::Int::sub(_6, _1);
    _16 = rt::Int::sub(_17, _2);
    _14 = T0_RefSlice { f0: _15, f1: _16 };
    _20 = _14.f1;
    _18 = _14.f0;
    _4 = T0_RefSlice { f0: _18, f1: _20 };
    _20 = _4.f1;
    _18 = _4.f0;
    _3 = T0_RefSlice { f0: _18, f1: _20 };
    return _3;
}

/// `alloc::vec::impl-Vec-T-A-2::len<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f57_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `kodecs_rtmp_wire::handshake::impl-Handshake::answer`
pub unsafe fn f58_answer(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: T0_RefSlice;
    let mut _3: T0_RefSlice;
    let mut _4: *mut u8;
    let mut _5: T64_RangeTo;
    let mut _6: T67_Option;
    let mut _7: T17_Side;
    let mut _8: T0_RefSlice;
    let mut _9: T17_Side;
    let mut _11: *mut u8;
    let mut _12: T0_RefSlice;
    let mut _13: ();
    let mut _14: *mut u8;
    let mut _15: [u8; 32];
    let mut _16: T0_RefSlice;
    let mut _17: *mut u8;
    let mut _18: T0_RefSlice;
    let mut _19: *mut u8;
    let mut _20: T66_Range;
    let mut _21: usize;
    let mut _22: usize;
    let mut _23: T17_Side;
    let mut _24: T0_RefSlice;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: [u8; 32];
    let mut _29: *mut u8;
    let mut _30: T0_RefSlice;
    let mut _31: ();
    let mut _33: *mut u8;
    let mut _34: T0_RefSlice;
    let mut _35: *mut u8;
    let mut _36: *mut u8;
    let mut _37: *mut u8;
    let mut _38: T0_RefSlice;
    let mut _39: *mut u8;
    let mut _40: *mut u8;
    let mut _41: T0_RefSlice;
    let mut _42: T0_RefSlice;
    let mut _43: *mut u8;
    let mut _44: *mut u8;
    let mut _45: *mut u8;
    let mut _46: ();
    let mut _47: [u8; 32];
    let mut _48: *mut u8;
    let mut _50: usize;
    let mut _51: u32;
    _4 = _0.wrapping_add(rt::pick(4, 8));
    _3 = f85_deref(_4);
    _5 = T64_RangeTo { f0: 1536usize };
    _2 = f112_index(_5, _3);
    _9 = _0.cast::<T17_Side>().read();
    _7 = f115_other(_9);
    _50 = _2.f1;
    _48 = _2.f0;
    _8 = T0_RefSlice { f0: _48, f1: _50 };
    _6 = f116_digest_of(_7, _8);
    _51 = rt::Enum::variant_of(&_6);
    match _51 as u32 {
        0 => {
            _50 = _2.f1;
            _48 = _2.f0;
            _12 = T0_RefSlice { f0: _48, f1: _50 };
            _11 = _1;
            _13 = f48_extend_from_slice(_11, _12);
        }
        1 => {
            {
                let mut storage = core::mem::MaybeUninit::<[u8; 32]>::uninit();
                _14 = (&raw mut storage).cast::<u8>();
                _15 = rt::field::<_, [u8; 32]>(&_6, 1, 1);
                _14.cast::<[u8; 32]>().write(_15);
                {
                    let mut storage = core::mem::MaybeUninit::<[u8; 32]>::uninit();
                    _17 = (&raw mut storage).cast::<u8>();
                    _19 = _0.wrapping_add(rt::pick(16, 32));
                    _18 = f85_deref(_19);
                    _21 = rt::Int::sub(1536usize, 8usize);
                    _22 = rt::Int::sub(3064usize, 32usize);
                    _20 = T66_Range { f0: _21, f1: _22 };
                    _16 = f117_index(_20, _18);
                    _23 = _0.cast::<T17_Side>().read();
                    _26 = _14;
                    _25 = _26;
                    _50 = 32usize;
                    _24 = T0_RefSlice { f0: _25, f1: _50 };
                    _27 = f118_sign_answer(_23, _24);
                    _17.cast::<[u8; 32]>().write(_27);
                    _50 = _16.f1;
                    _48 = _16.f0;
                    _30 = T0_RefSlice { f0: _48, f1: _50 };
                    _29 = _1;
                    _31 = f48_extend_from_slice(_29, _30);
                    {
                        let mut storage = core::mem::MaybeUninit::<[u8; 32]>::uninit();
                        _37 = (&raw mut storage).cast::<u8>();
                        _40 = _17;
                        _39 = _40;
                        _50 = 32usize;
                        _38 = T0_RefSlice { f0: _39, f1: _50 };
                        _50 = _16.f1;
                        _48 = _16.f0;
                        _41 = T0_RefSlice { f0: _48, f1: _50 };
                        _45 = S1_promoted_0.get();
                        _44 = _45;
                        _43 = _44;
                        _50 = 0usize;
                        _42 = T0_RefSlice { f0: _43, f1: _50 };
                        _47 = f119_hmac(_38, _41, _42);
                        _37.cast::<[u8; 32]>().write(_47);
                        _36 = _37;
                        _35 = _36;
                        _50 = 32usize;
                        _34 = T0_RefSlice { f0: _35, f1: _50 };
                        _33 = _1;
                        _46 = f48_extend_from_slice(_33, _34);
                    }
                }
            }
        }
        _ => {
            rt::unreachable();
        }
    }
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::split_off<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f59_split_off(mut _0: *mut u8, mut _1: usize, mut _2: T42_Location) -> T12_Vec {
    let mut _3: T12_Vec;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: bool;
    let mut _8: T7_RefStr;
    let mut _9: *mut u8;
    let mut _10: T0_RefSlice;
    let mut _11: T68_generated_7f443bcd057b90f4;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T14_Global;
    let mut _16: T12_Vec;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: ();
    let mut _23: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T12_Vec>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _0;
        _4 = f57_len(_6);
        _7 = _4 < _1;
        if _7 {
            _9 = S2_string_0.get();
            _23 = 19usize;
            _10 = T0_RefSlice { f0: _9, f1: _23 };
            _8 = T7_RefStr { f0: _10 };
            _11 = f120_abort(_8, _2);
            rt::unreachable();
        }
        _12 = rt::Int::sub(_4, _1);
        _14 = _0;
        _13 = f121_allocator(_14);
        _15 = _13.cast::<T14_Global>().read();
        _16 = f122_with_capacity_in(_12, _15);
        _5.cast::<T12_Vec>().write(_16);
        _19 = _5;
        _18 = _0;
        _20 = f123_move_tail(_18, _1, _19);
        _3 = _5.cast::<T12_Vec>().read();
    }
    return _3;
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<u8, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<u8>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f60_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T13_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T14_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T14_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f124_truncate(_3, 0usize);
    _2 = _1.cast::<T13_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T14_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T14_Global>().read();
        _5.cast::<T14_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f125_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T14_Global>().read();
        _12.cast::<T14_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f126_drop(_15);
    return ();
}

/// `alloc::vec::impl-Vec-T-A::as_slice<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f61_as_slice(mut _0: *mut u8) -> T0_RefSlice {
    let mut _1: T0_RefSlice;
    let mut _2: T0_RefSlice;
    let mut _3: T0_RefSlice;
    let mut _4: *mut u8;
    let mut _6: usize;
    _3 = f85_deref(_0);
    _6 = _3.f1;
    _4 = _3.f0;
    _2 = T0_RefSlice { f0: _4, f1: _6 };
    _6 = _2.f1;
    _4 = _2.f0;
    _1 = T0_RefSlice { f0: _4, f1: _6 };
    return _1;
}

/// `alloc::vec::impl-Vec-T::new<kodecs_rtmp_wire::chunk::Stream>`
#[inline]
pub unsafe fn f62_new() -> T25_Vec {
    let mut _0: T25_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T26_Header;
    let mut _6: T14_Global;
    _1 = f127_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T26_Header { f0: _2, f1: 0usize, f2: 0usize };
    _6 = T14_Global {  };
    _0 = T25_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `kodecs_rtmp_wire::chunk::impl-Decoder::read`
pub unsafe fn f63_read(mut _0: *mut u8, mut _1: T0_RefSlice) -> T27_Result {
    let mut _3: usize;
    let mut _4: T27_Result;
    let mut _5: T30_ChunkError;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T27_Result;
    let mut _13: T30_ChunkError;
    let mut _14: bool;
    let mut _15: usize;
    let mut _16: T12_Vec;
    let mut _18: *mut u8;
    let mut _19: usize;
    let mut _20: T42_Location;
    let mut _22: *mut u8;
    let mut _23: T0_RefSlice;
    let mut _24: ();
    let mut _25: bool;
    let mut _26: bool;
    let mut _27: T70_Result;
    let mut _28: *mut u8;
    let mut _29: bool;
    let mut _30: T30_ChunkError;
    let mut _31: T27_Result;
    let mut _32: T27_Result;
    let mut _33: T28_Option;
    let mut _34: T69_Step;
    let mut _35: T71_Result;
    let mut _36: *mut u8;
    let mut _37: T69_Step;
    let mut _38: T30_ChunkError;
    let mut _39: T27_Result;
    let mut _40: T27_Result;
    let mut _41: T28_Option;
    let mut _42: T29_Message;
    let mut _43: T27_Result;
    let mut _44: T28_Option;
    let mut _45: *mut u8;
    let mut _47: usize;
    let mut _48: u32;
    let mut _49: ();
    'b0: {
        'b1: {
            _48 = <T24_Stage as rt::Enum>::variant(_0.wrapping_add(rt::pick(4, 8)), true);
            match _48 as u32 {
                2 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _5 = T30_ChunkError::v5();
            _4 = T27_Result::v1(_5);
            return _4;
        }
    }
    _7 = _0.wrapping_add(rt::pick(28, 56));
    _6 = f57_len(_7);
    _8 = _0.wrapping_add(rt::pick(40, 80)).cast::<usize>().read();
    _3 = rt::Int::sub(_6, _8);
    _10 = f52_len(_1);
    _11 = rt::Int::sub(67108864usize, _3);
    _9 = _10 > _11;
    if _9 {
        _13 = T30_ChunkError::v3();
        _12 = T27_Result::v1(_13);
        return _12;
    }
    _15 = _0.wrapping_add(rt::pick(40, 80)).cast::<usize>().read();
    _14 = _15 > _3;
    if _14 {
        _19 = _0.wrapping_add(rt::pick(40, 80)).cast::<usize>().read();
        _18 = _0.wrapping_add(rt::pick(28, 56));
        _20 = T42_Location::v0();
        _16 = f59_split_off(_18, _19, _20);
        _45 = _0.wrapping_add(rt::pick(28, 56));
        _49 = f60_drop(_45);
        _45.cast::<T12_Vec>().write(_16);
        _0.wrapping_add(rt::pick(40, 80)).cast::<usize>().write(0usize);
    }
    _47 = _1.f1;
    _45 = _1.f0;
    _23 = T0_RefSlice { f0: _45, f1: _47 };
    _22 = _0.wrapping_add(rt::pick(28, 56));
    _24 = f48_extend_from_slice(_22, _23);
    'b2: {
        'l3: loop {
            'b4: {
                'b5: {
                    _48 = <T24_Stage as rt::Enum>::variant(_0.wrapping_add(rt::pick(4, 8)), true);
                    match _48 as u32 {
                        0 => {
                        }
                        _ => {
                            break 'b5;
                        }
                    }
                    _28 = _0;
                    _27 = f128_read_header(_28);
                    _48 = rt::Enum::variant_of(&_27);
                    match _48 as u32 {
                        0 => {
                            _29 = rt::field::<_, bool>(&_27, 0, 4);
                            _26 = _29;
                        }
                        1 => {
                            _30 = rt::field::<_, T30_ChunkError>(&_27, 1, 0);
                            _31 = T27_Result::v1(_30);
                            return _31;
                        }
                        _ => {
                            rt::unreachable();
                        }
                    }
                    _25 = !_26;
                    if _25 {
                        _33 = T28_Option::v0();
                        _32 = T27_Result::v0(_33);
                        return _32;
                    }
                    break 'b4;
                }
            }
            _36 = _0;
            _35 = f129_read_data(_36);
            _48 = rt::Enum::variant_of(&_35);
            match _48 as u32 {
                0 => {
                    _37 = rt::field::<_, T69_Step>(&_35, 0, 0);
                    _34 = _37;
                }
                1 => {
                    _38 = rt::field::<_, T30_ChunkError>(&_35, 1, rt::pick(4, 8));
                    _39 = T27_Result::v1(_38);
                    return _39;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _48 = rt::Enum::variant_of(&_34);
            match _48 as u32 {
                0 => {
                    _41 = T28_Option::v0();
                    _40 = T27_Result::v0(_41);
                    return _40;
                }
                1 => {
                }
                2 => {
                    _42 = rt::field::<_, T29_Message>(&_34, 2, rt::pick(4, 8));
                    _44 = T28_Option::v1(_42);
                    _43 = T27_Result::v0(_44);
                    return _43;
                }
                _ => {
                    rt::unreachable();
                }
            }
        }
    }
    rt::unreachable()
}

/// `core::result::impl-Result-T-E::is_err<core::option::Option<kodecs_rtmp_wire::chunk::Message>, kodecs_rtmp_wire::chunk::ChunkError>`
#[inline]
pub unsafe fn f64_is_err(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T27_Result as rt::Enum>::variant(_0, true);
    match _5 as u32 {
        0 => {
            _1 = false;
        }
        1 => {
            _1 = true;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<kodecs_rtmp_wire::chunk::Stream, alloc::alloc::Global, impl kodecs_rtmp_wire::chunk::Stream::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f65_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T26_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T14_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T14_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f130_truncate(_3, 0usize);
    _2 = _1.cast::<T26_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T14_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(rt::pick(12, 24));
        _7 = _6.cast::<T14_Global>().read();
        _5.cast::<T14_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f131_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(rt::pick(12, 24));
        _14 = _5.cast::<T14_Global>().read();
        _12.cast::<T14_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(rt::pick(12, 24));
    _19 = f126_drop(_15);
    return ();
}

/// `kodecs_rtmp_wire::chunk::find`
pub unsafe fn f66_find(mut _0: *mut u8, mut _1: u32) -> T46_Option {
    let mut _2: T46_Option;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: T72_RefSlice;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: u32;
    let mut _12: T46_Option;
    let mut _13: *mut u8;
    let mut _15: usize;
    let mut _19: *mut u8;
    _3 = 0usize;
    'b0: {
        'l1: loop {
            _5 = _3;
            _6 = f132_len(_0);
            _4 = _5 < _6;
            if _4 {
                _9 = _0;
                _8 = f133_deref(_9);
                _10 = _3;
                _15 = _8.f1;
                _13 = _8.f0;
                _15 = rt::Int::sub(_15, _10);
                _15 = rt::Int::sub(_15, 1usize);
                _19 = _13.cast::<T44_Stream>().wrapping_add(_10).cast::<u8>();
                _11 = _19.cast::<u32>().read();
                _7 = _11 == _1;
                if _7 {
                    _12 = T46_Option::v1(_3);
                    return _12;
                }
                _3 = rt::Int::add(_3, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _2 = T46_Option::v0();
    return _2;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<kodecs_rtmp_wire::chunk::Stream, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f67_deref_mut(mut _0: *mut u8) -> T47_MutSlice {
    let mut _1: T47_MutSlice;
    let mut _2: T47_MutSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T47_MutSlice;
    let mut _6: T47_MutSlice;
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
    _6 = f134_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T47_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T47_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T47_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::option::impl-Option-T::take<kodecs_rtmp_wire::chunk::Assembly>`
#[inline]
pub unsafe fn f68_take(mut _0: *mut u8) -> T45_Option {
    let mut _1: T45_Option;
    let mut _3: *mut u8;
    let mut _4: T45_Option;
    _4 = T45_Option::v0();
    _3 = _0;
    _1 = f135_replace(_3, _4);
    return _1;
}

/// `core::num::bytes::impl-u32::to_be_bytes`
#[inline]
pub unsafe fn f69_to_be_bytes(mut _0: u32) -> [u8; 4] {
    let mut _1: [u8; 4];
    let mut _2: u32;
    _2 = f136_swap_bytes(_0);
    _1 = f137_to_le_bytes(_2);
    return _1;
}

/// `kodecs_rtmp_wire::serializer::slot_of`
pub unsafe fn f70_slot_of(mut _0: u8) -> usize {
    let mut _1: usize;
    let mut _2: u8;
    let mut _3: bool;
    let mut _4: bool;
    'b0: {
        'b1: {
            _3 = _0 >= 1u8;
            if _3 {
            } else {
                break 'b1;
            }
            _4 = _0 <= 6u8;
            if _4 {
            } else {
                break 'b1;
            }
            _1 = 0usize;
            break 'b0;
        }
        _2 = _0;
        match _2 as u8 {
            18 | 19 => {
                'b2: {
                    _1 = 1usize;
                    break 'b0;
                }
            }
            9 => {
                'b3: {
                    _1 = 2usize;
                    break 'b0;
                }
            }
            8 => {
                'b4: {
                    _1 = 3usize;
                    break 'b0;
                }
            }
            _ => {
            }
        }
        'b5: {
            _1 = 4usize;
            break 'b0;
        }
    }
    return _1;
}

/// `kodecs_rtmp_wire::serializer::impl-Encoder::compress`
pub unsafe fn f71_compress(mut _0: *mut u8, mut _1: usize, mut _2: T31_Outgoing, mut _3: T32_Options) -> T48_generated_5515cc7a453fbe40 {
    let mut _4: T48_generated_5515cc7a453fbe40;
    let mut _5: u32;
    let mut _6: u8;
    let mut _7: u32;
    let mut _8: T0_RefSlice;
    let mut _9: T36_Header;
    let mut _10: T36_Header;
    let mut _11: u32;
    let mut _12: T36_Header;
    let mut _13: u32;
    let mut _14: usize;
    let mut _15: bool;
    let mut _16: T48_generated_5515cc7a453fbe40;
    let mut _17: usize;
    let mut _18: bool;
    let mut _19: T36_Header;
    let mut _20: bool;
    let mut _21: T48_generated_5515cc7a453fbe40;
    let mut _22: bool;
    let mut _23: u32;
    let mut _24: T48_generated_5515cc7a453fbe40;
    let mut _25: u32;
    let mut _26: u32;
    let mut _27: bool;
    let mut _28: bool;
    let mut _29: u8;
    let mut _30: u32;
    let mut _31: u32;
    let mut _32: bool;
    let mut _33: u32;
    let mut _37: u32;
    let mut _40: *mut u8;
    _5 = _2.f0;
    _6 = _2.f1;
    _7 = _2.f2;
    _8 = _2.f3;
    _14 = f52_len(_8);
    _13 = rt::exact!(_14, usize, u32);
    _9 = T36_Header { f0: _5, f1: _5, f2: _13, f3: _6, f4: _7 };
    _15 = _3.f0;
    if _15 {
        _16 = T48_generated_5515cc7a453fbe40 { f0: 0u8, f1: _9 };
        return _16;
    }
    _17 = _1;
    'b0: {
        'b1: {
            _40 = _0.wrapping_add(rt::pick(4, 8)).cast::<T34_Option>().wrapping_add(_17).cast::<u8>();
            _37 = <T34_Option as rt::Enum>::variant(_40, true);
            match _37 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _40 = _0.wrapping_add(rt::pick(4, 8)).cast::<T34_Option>().wrapping_add(_17).cast::<u8>();
            _20 = _40.wrapping_add(20).cast::<bool>().read();
            _18 = _20 == false;
            if _18 {
            } else {
                break 'b1;
            }
            _40 = _0.wrapping_add(rt::pick(4, 8)).cast::<T34_Option>().wrapping_add(_17).cast::<u8>();
            _19 = _40.cast::<T36_Header>().read();
            _10 = _19;
            break 'b0;
        }
        'b2: {
            _21 = T48_generated_5515cc7a453fbe40 { f0: 0u8, f1: _9 };
            return _21;
        }
    }
    _23 = _10.f4;
    _22 = _7 != _23;
    if _22 {
        _24 = T48_generated_5515cc7a453fbe40 { f0: 0u8, f1: _9 };
        return _24;
    }
    _25 = _10.f0;
    _11 = f138_wrapping_sub(_5, _25);
    _26 = _9.f2;
    _12 = T36_Header { f0: _5, f1: _11, f2: _26, f3: _6, f4: _7 };
    'b3: {
        'b4: {
            'b5: {
                'b6: {
                    _29 = _10.f3;
                    _27 = _6 != _29;
                    if _27 {
                    } else {
                        break 'b6;
                    }
                    break 'b5;
                }
                _30 = _9.f2;
                _31 = _10.f2;
                _28 = _30 != _31;
                if _28 {
                } else {
                    break 'b4;
                }
            }
            _4 = T48_generated_5515cc7a453fbe40 { f0: 1u8, f1: _12 };
            break 'b3;
        }
        _33 = _10.f1;
        _32 = _11 != _33;
        if _32 {
            _4 = T48_generated_5515cc7a453fbe40 { f0: 2u8, f1: _12 };
        } else {
            _4 = T48_generated_5515cc7a453fbe40 { f0: 3u8, f1: _12 };
        }
    }
    return _4;
}

/// `kodecs_rtmp_wire::serializer::write`
pub unsafe fn f72_write(mut _0: u8, mut _1: u8, mut _2: T36_Header, mut _3: *mut u8) -> () {
    let mut _5: *mut u8;
    let mut _6: u8;
    let mut _7: u8;
    let mut _8: ();
    let mut _9: bool;
    let mut _10: u32;
    let mut _11: u32;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: bool;
    let mut _15: u32;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _19: *mut u8;
    let mut _20: u8;
    let mut _21: ();
    let mut _22: bool;
    let mut _24: *mut u8;
    let mut _25: T0_RefSlice;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: *mut u8;
    let mut _29: ();
    let mut _30: u32;
    let mut _31: [u8; 4];
    let mut _32: bool;
    let mut _33: u32;
    let mut _35: *mut u8;
    let mut _36: T0_RefSlice;
    let mut _37: *mut u8;
    let mut _38: *mut u8;
    let mut _39: *mut u8;
    let mut _40: ();
    let mut _41: u32;
    let mut _42: [u8; 4];
    let mut _45: usize;
    _7 = rt::Int::mul(_0, 64u8);
    _6 = rt::Int::add(_7, _1);
    _5 = _3;
    _8 = f46_push(_5, _6);
    _9 = _0 < 3u8;
    if _9 {
        _11 = _2.f1;
        _10 = f139_min(_11, 16777215u32);
        _12 = _3;
        _13 = f140_push_three(_10, _12);
    }
    _14 = _0 < 2u8;
    if _14 {
        _15 = _2.f2;
        _16 = _3;
        _17 = f140_push_three(_15, _16);
        _20 = _2.f3;
        _19 = _3;
        _21 = f46_push(_19, _20);
    }
    _22 = _0 < 1u8;
    if _22 {
        {
            let mut storage = core::mem::MaybeUninit::<[u8; 4]>::uninit();
            _28 = (&raw mut storage).cast::<u8>();
            _30 = _2.f4;
            _31 = f137_to_le_bytes(_30);
            _28.cast::<[u8; 4]>().write(_31);
            _27 = _28;
            _26 = _27;
            _45 = 4usize;
            _25 = T0_RefSlice { f0: _26, f1: _45 };
            _24 = _3;
            _29 = f48_extend_from_slice(_24, _25);
        }
    }
    _33 = _2.f1;
    _32 = _33 >= 16777215u32;
    if _32 {
        {
            let mut storage = core::mem::MaybeUninit::<[u8; 4]>::uninit();
            _39 = (&raw mut storage).cast::<u8>();
            _41 = _2.f1;
            _42 = f69_to_be_bytes(_41);
            _39.cast::<[u8; 4]>().write(_42);
            _38 = _39;
            _37 = _38;
            _45 = 4usize;
            _36 = T0_RefSlice { f0: _37, f1: _45 };
            _35 = _3;
            _40 = f48_extend_from_slice(_35, _36);
        }
    }
    return ();
}

/// `core::cmp::impl-usize::min`
#[inline]
pub unsafe fn f73_min(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `core::slice::impl-RefSlice-a-T::split_at<u8>`
#[inline]
pub unsafe fn f74_split_at(mut _0: T0_RefSlice, mut _1: usize) -> T49_generated_5515cc7a453fbe40 {
    let mut _2: T49_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T0_RefSlice;
    let mut _7: T0_RefSlice;
    let mut _8: T0_RefSlice;
    let mut _9: T0_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f141_element(_3, _1);
    _7 = T0_RefSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T0_RefSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T0_RefSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T0_RefSlice { f0: _12, f1: _14 };
    _2 = T49_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `kodecs_rtmp_wire::cases::put_values`
pub unsafe fn f75_put_values(mut _0: T2_Values, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _6: *mut u8;
    let mut _7: u32;
    let mut _8: T63_Result;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: T2_Values;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T4_Result;
    let mut _16: T6_Value;
    let mut _17: T6_Value;
    let mut _18: *mut u8;
    let mut _19: ();
    let mut _20: T3_Amf0Error;
    let mut _21: T3_Amf0Error;
    let mut _22: *mut u8;
    let mut _23: ();
    let mut _27: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T2_Values>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T2_Values>().write(_0);
        {
            let mut storage = core::mem::MaybeUninit::<T2_Values>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _10 = _3;
            _9 = f1_len(_10);
            _8 = f106_try_from(_9);
            _7 = f107_unwrap_or(_8, 4294967295u32);
            _6 = _2;
            _11 = f142_put(_6, _7);
            _12 = _3.cast::<T2_Values>().read();
            _4.cast::<T2_Values>().write(_12);
            'b0: {
                'l1: loop {
                    {
                        let mut storage = core::mem::MaybeUninit::<T4_Result>::uninit();
                        _13 = (&raw mut storage).cast::<u8>();
                        _14 = _4;
                        _15 = f2_next(_14);
                        _13.cast::<T4_Result>().write(_15);
                        _27 = <T4_Result as rt::Enum>::variant(_13, true);
                        match _27 as u32 {
                            0 => {
                                _27 = <T5_Option as rt::Enum>::variant(_13, true);
                                match _27 as u32 {
                                    1 => {
                                        _16 = _13.cast::<T6_Value>().read();
                                        _17 = _16;
                                        _18 = _2;
                                        _19 = f143_put_value(_17, _1, _18);
                                    }
                                    0 => {
                                        return ();
                                    }
                                    _ => {
                                        rt::unreachable();
                                    }
                                }
                            }
                            1 => {
                                _20 = _13.wrapping_add(1).cast::<T3_Amf0Error>().read();
                                _21 = _20;
                                _22 = _2;
                                _23 = f76_put_error(_21, _22);
                                return ();
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                }
            }
        }
    }
    rt::unreachable()
}

/// `kodecs_rtmp_wire::cases::put_error`
pub unsafe fn f76_put_error(mut _0: T3_Amf0Error, mut _1: *mut u8) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    let mut _4: u8;
    let mut _6: *mut u8;
    let mut _7: T0_RefSlice;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: [u8; 2];
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _19: usize;
    let mut _20: u32;
    _20 = rt::Enum::variant_of(&_0);
    match _20 as u32 {
        0 => {
            _2 = _1;
            _3 = f46_push(_2, 200u8);
        }
        1 => {
            _4 = rt::field::<_, u8>(&_0, 1, 1);
            {
                let mut storage = core::mem::MaybeUninit::<[u8; 2]>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                _12 = [201u8, _4];
                _10.cast::<[u8; 2]>().write(_12);
                _9 = _10;
                _8 = _9;
                _19 = 2usize;
                _7 = T0_RefSlice { f0: _8, f1: _19 };
                _6 = _1;
                _11 = f48_extend_from_slice(_6, _7);
            }
        }
        2 => {
            _13 = _1;
            _14 = f46_push(_13, 202u8);
        }
        3 => {
            _15 = _1;
            _16 = f46_push(_15, 203u8);
        }
        _ => {
            rt::unreachable();
        }
    }
    return ();
}

/// `core::result::impl-Result-T-E::ok<kodecs_rtmp_wire::amf0::Values, kodecs_rtmp_wire::amf0::Amf0Error, impl kodecs_rtmp_wire::amf0::Amf0Error::impl-Drop>`
#[inline]
pub unsafe fn f77_ok(mut _0: T1_Result) -> T50_Option {
    let mut _1: *mut u8;
    let mut _2: T50_Option;
    let mut _3: T2_Values;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _8: u32;
    let mut _9: ();
    {
        let mut storage = core::mem::MaybeUninit::<T1_Result>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _4 = false;
        _1.cast::<T1_Result>().write(_0);
        _8 = <T1_Result as rt::Enum>::variant(_1, true);
        match _8 as u32 {
            0 => {
                _3 = _1.cast::<T2_Values>().read();
                _2 = T50_Option::v1(_3);
            }
            1 => {
                _4 = true;
                _2 = T50_Option::v0();
            }
            _ => {
                rt::unreachable();
            }
        }
        if _4 {
            _5 = _1.wrapping_add(rt::pick(4, 8));
            _9 = f144_drop(_5);
        }
        _4 = false;
        return _2;
    }
    rt::unreachable()
}

/// `kodecs_rtmp_wire::cases::split_byte`
pub unsafe fn f78_split_byte(mut _0: T0_RefSlice) -> T52_generated_5515cc7a453fbe40 {
    let mut _1: T52_generated_5515cc7a453fbe40;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: u8;
    let mut _5: T0_RefSlice;
    let mut _6: usize;
    let mut _7: T0_RefSlice;
    let mut _8: T0_RefSlice;
    let mut _9: T0_RefSlice;
    let mut _10: T0_RefSlice;
    let mut _11: *mut u8;
    let mut _13: usize;
    let mut _17: *mut u8;
    _3 = _0.f1;
    _2 = _3 >= 1usize;
    if _2 {
        _6 = 0usize;
        _13 = _0.f1;
        _11 = _0.f0;
        _13 = rt::Int::sub(_13, _6);
        _13 = rt::Int::sub(_13, 1usize);
        _17 = _11.wrapping_add(_6);
        _4 = _17.read();
        _7 = _0;
        _8 = f56_middle(_7, 1usize, 0usize);
        _5 = _8;
        _13 = _5.f1;
        _11 = _5.f0;
        _9 = T0_RefSlice { f0: _11, f1: _13 };
        _1 = T52_generated_5515cc7a453fbe40 { f0: _4, f1: _9 };
    } else {
        _13 = _0.f1;
        _11 = _0.f0;
        _10 = T0_RefSlice { f0: _11, f1: _13 };
        _1 = T52_generated_5515cc7a453fbe40 { f0: 0u8, f1: _10 };
    }
    return _1;
}

/// `core::slice::ends::impl-RefSlice-a-T::split_at_checked<u8>`
pub unsafe fn f79_split_at_checked(mut _0: T0_RefSlice, mut _1: usize) -> T53_Option {
    let mut _2: T53_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T53_Option;
    let mut _6: T49_generated_5515cc7a453fbe40;
    _4 = f52_len(_0);
    _3 = _4 < _1;
    if _3 {
        _5 = T53_Option::v0();
        return _5;
    }
    _6 = f74_split_at(_0, _1);
    _2 = T53_Option::v1(_6);
    return _2;
}

/// `kodecs_rtmp_wire::cases::impl-Pieces-a::next`
pub unsafe fn f80_next(mut _0: *mut u8) -> T0_RefSlice {
    let mut _1: T0_RefSlice;
    let mut _2: T0_RefSlice;
    let mut _3: usize;
    let mut _4: T0_RefSlice;
    let mut _5: T0_RefSlice;
    let mut _6: T0_RefSlice;
    let mut _7: bool;
    let mut _8: u32;
    let mut _9: u32;
    let mut _10: u32;
    let mut _11: u32;
    let mut _12: u32;
    let mut _13: bool;
    let mut _14: u32;
    let mut _15: u32;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: u32;
    let mut _21: u32;
    let mut _22: u32;
    let mut _23: T49_generated_5515cc7a453fbe40;
    let mut _24: T0_RefSlice;
    let mut _25: T0_RefSlice;
    let mut _26: *mut u8;
    let mut _28: usize;
    _6 = _0.cast::<T0_RefSlice>().read();
    _3 = f52_len(_6);
    _8 = _0.wrapping_add(rt::pick(8, 16)).cast::<u32>().read();
    _7 = _8 != 0u32;
    if _7 {
        _12 = _0.wrapping_add(rt::pick(8, 16)).cast::<u32>().read();
        _11 = f145_wrapping_mul(_12, 1103515245u32);
        _10 = f84_wrapping_add(_11, 12345u32);
        _0.wrapping_add(rt::pick(8, 16)).cast::<u32>().write(_10);
        _15 = _0.wrapping_add(rt::pick(8, 16)).cast::<u32>().read();
        _14 = rt::Int::shr(_15, 30i32 as u64);
        _13 = _14 == 0u32;
        if _13 {
            _9 = 8u32;
        } else {
            _9 = 2048u32;
        }
        _17 = _3;
        _22 = _0.wrapping_add(rt::pick(8, 16)).cast::<u32>().read();
        _21 = rt::Int::shr(_22, 8i32 as u64);
        _20 = rt::Int::rem(_21, _9);
        _19 = _20 as usize;
        _18 = rt::Int::add(1usize, _19);
        _16 = f73_min(_17, _18);
        _3 = _16;
    }
    _24 = _0.cast::<T0_RefSlice>().read();
    _23 = f74_split_at(_24, _3);
    _4 = _23.f0;
    _5 = _23.f1;
    _28 = _5.f1;
    _26 = _5.f0;
    _25 = T0_RefSlice { f0: _26, f1: _28 };
    _0.cast::<T0_RefSlice>().write(_25);
    _28 = _4.f1;
    _26 = _4.f0;
    _2 = T0_RefSlice { f0: _26, f1: _28 };
    _28 = _2.f1;
    _26 = _2.f0;
    _1 = T0_RefSlice { f0: _26, f1: _28 };
    return _1;
}

/// `kodecs_rtmp_wire::cases::put_bytes`
pub unsafe fn f81_put_bytes(mut _0: *mut u8, mut _1: T0_RefSlice) -> () {
    let mut _3: *mut u8;
    let mut _4: u32;
    let mut _5: T63_Result;
    let mut _6: usize;
    let mut _7: ();
    let mut _9: *mut u8;
    let mut _10: T0_RefSlice;
    let mut _11: ();
    let mut _12: *mut u8;
    let mut _14: usize;
    _6 = f52_len(_1);
    _5 = f106_try_from(_6);
    _4 = f107_unwrap_or(_5, 4294967295u32);
    _3 = _0;
    _7 = f142_put(_3, _4);
    _14 = _1.f1;
    _12 = _1.f0;
    _10 = T0_RefSlice { f0: _12, f1: _14 };
    _9 = _0;
    _11 = f48_extend_from_slice(_9, _10);
    return ();
}

/// `kodecs_rtmp_wire::cases::decode_chunks`
pub unsafe fn f82_decode_chunks(mut _0: T0_RefSlice, mut _1: u8, mut _2: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T23_Decoder;
    let mut _6: T0_RefSlice;
    let mut _7: u32;
    let mut _8: T51_Pieces;
    let mut _9: T0_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: *mut u8;
    let mut _20: *mut u8;
    let mut _21: T0_RefSlice;
    let mut _22: T27_Result;
    let mut _23: *mut u8;
    let mut _24: T29_Message;
    let mut _25: *mut u8;
    let mut _26: ();
    let mut _28: *mut u8;
    let mut _29: u32;
    let mut _30: *mut u8;
    let mut _31: ();
    let mut _33: *mut u8;
    let mut _34: u32;
    let mut _35: *mut u8;
    let mut _36: ();
    let mut _38: *mut u8;
    let mut _39: u8;
    let mut _40: *mut u8;
    let mut _41: ();
    let mut _43: *mut u8;
    let mut _44: T0_RefSlice;
    let mut _45: T0_RefSlice;
    let mut _46: *mut u8;
    let mut _47: ();
    let mut _48: *mut u8;
    let mut _49: u8;
    let mut _50: *mut u8;
    let mut _51: T0_RefSlice;
    let mut _52: T0_RefSlice;
    let mut _53: *mut u8;
    let mut _54: *mut u8;
    let mut _55: ();
    let mut _56: T30_ChunkError;
    let mut _57: T30_ChunkError;
    let mut _58: *mut u8;
    let mut _59: ();
    let mut _60: *mut u8;
    let mut _62: *mut u8;
    let mut _63: T0_RefSlice;
    let mut _64: *mut u8;
    let mut _65: *mut u8;
    let mut _66: *mut u8;
    let mut _67: T30_ChunkError;
    let mut _68: T27_Result;
    let mut _69: T30_ChunkError;
    let mut _70: *mut u8;
    let mut _71: ();
    let mut _72: T0_RefSlice;
    let mut _73: *mut u8;
    let mut _74: *mut u8;
    let mut _75: *mut u8;
    let mut _76: bool;
    let mut _77: T0_RefSlice;
    let mut _79: *mut u8;
    let mut _80: u32;
    let mut _81: usize;
    let mut _82: *mut u8;
    let mut _83: ();
    let mut _84: *mut u8;
    let mut _86: usize;
    let mut _87: u32;
    let mut _88: ();
    {
        let mut storage = core::mem::MaybeUninit::<T23_Decoder>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T51_Pieces>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _5 = f12_new();
            _3.cast::<T23_Decoder>().write(_5);
            _86 = _0.f1;
            _84 = _0.f0;
            _6 = T0_RefSlice { f0: _84, f1: _86 };
            _7 = _1 as u32;
            _8 = T51_Pieces { f0: _6, f1: _7 };
            _4.cast::<T51_Pieces>().write(_8);
            'b0: {
                'l1: loop {
                    _10 = _4;
                    _9 = f80_next(_10);
                    _11 = 0usize;
                    'b2: {
                        'b3: {
                            _12 = _11;
                            _13 = f52_len(_0);
                            'b4: {
                                'b5: {
                                    _14 = _13;
                                    'b6: {
                                        'l7: loop {
                                            _15 = _12 < _14;
                                            if _15 {
                                                _16 = _12;
                                                _17 = _12.wrapping_add(1usize);
                                                _12 = _17;
                                                {
                                                    let mut storage = core::mem::MaybeUninit::<T27_Result>::uninit();
                                                    _18 = (&raw mut storage).cast::<u8>();
                                                    _86 = _9.f1;
                                                    _84 = _9.f0;
                                                    _21 = T0_RefSlice { f0: _84, f1: _86 };
                                                    _20 = _3;
                                                    _22 = f13_next(_20, _21);
                                                    _18.cast::<T27_Result>().write(_22);
                                                    _87 = <T27_Result as rt::Enum>::variant(_18, true);
                                                    match _87 as u32 {
                                                        0 => {
                                                            _87 = <T28_Option as rt::Enum>::variant(_18.wrapping_add(rt::pick(4, 8)), true);
                                                            match _87 as u32 {
                                                                1 => {
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T29_Message>::uninit();
                                                                        _23 = (&raw mut storage).cast::<u8>();
                                                                        _24 = _18.wrapping_add(rt::pick(4, 8)).cast::<T29_Message>().read();
                                                                        _23.cast::<T29_Message>().write(_24);
                                                                        _25 = _2;
                                                                        _26 = f46_push(_25, 1u8);
                                                                        _30 = _23;
                                                                        _29 = f17_timestamp(_30);
                                                                        _28 = _2;
                                                                        _31 = f142_put(_28, _29);
                                                                        _35 = _23;
                                                                        _34 = f19_stream(_35);
                                                                        _33 = _2;
                                                                        _36 = f142_put(_33, _34);
                                                                        _40 = _23;
                                                                        _39 = f18_kind(_40);
                                                                        _38 = _2;
                                                                        _41 = f46_push(_38, _39);
                                                                        _46 = _23;
                                                                        _45 = f20_data(_46);
                                                                        _86 = _45.f1;
                                                                        _84 = _45.f0;
                                                                        _44 = T0_RefSlice { f0: _84, f1: _86 };
                                                                        _43 = _2;
                                                                        _47 = f81_put_bytes(_43, _44);
                                                                        _48 = _3;
                                                                        _50 = _23;
                                                                        _49 = f18_kind(_50);
                                                                        _53 = _23;
                                                                        _52 = f20_data(_53);
                                                                        _86 = _52.f1;
                                                                        _84 = _52.f0;
                                                                        _51 = T0_RefSlice { f0: _84, f1: _86 };
                                                                        _54 = _2;
                                                                        _55 = f146_follow(_48, _49, _51, _54);
                                                                        _84 = _23;
                                                                        _88 = f38_drop(_84);
                                                                    }
                                                                }
                                                                0 => {
                                                                    _84 = _18;
                                                                    _88 = f147_drop(_84);
                                                                    break 'b6;
                                                                }
                                                                _ => {
                                                                    rt::unreachable();
                                                                }
                                                            }
                                                        }
                                                        1 => {
                                                            _56 = _18.wrapping_add(4).cast::<T30_ChunkError>().read();
                                                            _57 = _56;
                                                            _58 = _2;
                                                            _59 = f148_put_chunk_error(_57, _58);
                                                            'b8: {
                                                                'b9: {
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T27_Result>::uninit();
                                                                        _60 = (&raw mut storage).cast::<u8>();
                                                                        _66 = S3_promoted_0.get();
                                                                        _65 = _66;
                                                                        _64 = _65;
                                                                        _86 = 0usize;
                                                                        _63 = T0_RefSlice { f0: _64, f1: _86 };
                                                                        _62 = _3;
                                                                        _68 = f13_next(_62, _63);
                                                                        _60.cast::<T27_Result>().write(_68);
                                                                        _87 = <T27_Result as rt::Enum>::variant(_60, true);
                                                                        match _87 as u32 {
                                                                            1 => {
                                                                            }
                                                                            _ => {
                                                                                _84 = _60;
                                                                                _88 = f147_drop(_84);
                                                                                break 'b9;
                                                                            }
                                                                        }
                                                                        _67 = _60.wrapping_add(4).cast::<T30_ChunkError>().read();
                                                                        _69 = _67;
                                                                        _70 = _2;
                                                                        _71 = f148_put_chunk_error(_69, _70);
                                                                        _84 = _60;
                                                                        _88 = f147_drop(_84);
                                                                    }
                                                                    break 'b8;
                                                                }
                                                            }
                                                            _84 = _18;
                                                            _88 = f147_drop(_84);
                                                            _84 = _3;
                                                            _88 = f37_drop(_84);
                                                            return ();
                                                        }
                                                        _ => {
                                                            rt::unreachable();
                                                        }
                                                    }
                                                }
                                                _75 = S4_promoted_1.get();
                                                _74 = _75;
                                                _73 = _74;
                                                _86 = 0usize;
                                                _72 = T0_RefSlice { f0: _73, f1: _86 };
                                                _9 = _72;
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
                    _77 = _4.cast::<T0_RefSlice>().read();
                    _76 = f41_is_empty(_77);
                    if _76 {
                        break 'b0;
                    }
                }
            }
            _82 = _3;
            _81 = f15_max_chunk(_82);
            _80 = rt::exact!(_81, usize, u32);
            _79 = _2;
            _83 = f142_put(_79, _80);
            _84 = _3;
            _88 = f37_drop(_84);
        }
    }
    return ();
}

/// `core::num::bits::impl-u32-2::rotate_right`
#[inline]
pub unsafe fn f83_rotate_right(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32;
    _2 = _0.rotate_right(_1 as u32 % u32::BITS);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u32::wrapping_add`
#[inline]
pub unsafe fn f84_wrapping_add(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32;
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f85_deref(mut _0: *mut u8) -> T0_RefSlice {
    let mut _1: T0_RefSlice;
    let mut _2: T0_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T0_RefSlice;
    let mut _6: T0_RefSlice;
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
    _6 = f149_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T0_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T0_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T0_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `kodecs_rtmp_wire::cases::hash`
pub unsafe fn f86_hash(mut _0: T0_RefSlice) -> u64 {
    let mut _1: u64;
    let mut _2: u64;
    let mut _3: T73_Iter;
    let mut _4: *mut u8;
    let mut _5: T74_Option;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u64;
    let mut _12: u8;
    let mut _13: *mut u8;
    let mut _16: u32;
    let mut _17: ();
    _2 = 14695981039346656037u64;
    _3 = f150_into_iter(_0);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T73_Iter>::uninit();
                _4 = (&raw mut storage).cast::<u8>();
                _4.cast::<T73_Iter>().write(_3);
                'b2: {
                    'l3: loop {
                        _6 = _4;
                        _5 = f151_next(_6);
                        _16 = rt::Enum::variant_of(&_5);
                        match _16 as u32 {
                            1 => {
                                _7 = rt::field::<_, *mut u8>(&_5, 1, 0);
                                _10 = _2;
                                _12 = _7.read();
                                _11 = _12 as u64;
                                _9 = _10 ^ _11;
                                _8 = f152_wrapping_mul(_9, 1099511628211u64);
                                _2 = _8;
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
                _13 = _4;
                _17 = f153_drop(_13);
            }
            break 'b0;
        }
    }
    _1 = _2;
    return _1;
}

/// `core::num::bits::impl-u64-2::rotate_left`
#[inline]
pub unsafe fn f87_rotate_left(mut _0: u64, mut _1: u32) -> u64 {
    let mut _2: u64;
    _2 = _0.rotate_left(_1 as u32 % u64::BITS);
    return _2;
}

/// `kodecs_rtmp_wire::amf0::impl-Reader-a::byte`
pub unsafe fn f88_byte(mut _0: *mut u8) -> T54_Result {
    let mut _1: T54_Result;
    let mut _2: T0_RefSlice;
    let mut _3: T56_Result;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: T0_RefSlice;
    let mut _7: T3_Amf0Error;
    let mut _8: T54_Result;
    let mut _9: u8;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _13: u32;
    let mut _16: *mut u8;
    _4 = _0;
    _3 = f91_take(_4, 1usize);
    _13 = rt::Enum::variant_of(&_3);
    match _13 as u32 {
        0 => {
            _6 = rt::field::<_, T0_RefSlice>(&_3, 0, 0);
            _2 = _6;
        }
        1 => {
            _7 = rt::field::<_, T3_Amf0Error>(&_3, 1, rt::pick(4, 8));
            _8 = T54_Result::v1(_7);
            return _8;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5 = 0usize;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _5);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.wrapping_add(_5);
    _9 = _16.read();
    _1 = T54_Result::v0(_9);
    return _1;
}

/// `kodecs_rtmp_wire::amf0::impl-Reader-a::number`
pub unsafe fn f89_number(mut _0: *mut u8, mut _1: usize) -> T55_Result {
    let mut _2: T55_Result;
    let mut _3: T0_RefSlice;
    let mut _4: u64;
    let mut _5: usize;
    let mut _6: T56_Result;
    let mut _7: *mut u8;
    let mut _8: T0_RefSlice;
    let mut _9: T3_Amf0Error;
    let mut _10: T55_Result;
    let mut _11: bool;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: usize;
    let mut _15: u8;
    let mut _16: *mut u8;
    let mut _18: usize;
    let mut _19: u32;
    let mut _22: *mut u8;
    _7 = _0;
    _6 = f91_take(_7, _1);
    _19 = rt::Enum::variant_of(&_6);
    match _19 as u32 {
        0 => {
            _8 = rt::field::<_, T0_RefSlice>(&_6, 0, 0);
            _3 = _8;
        }
        1 => {
            _9 = rt::field::<_, T3_Amf0Error>(&_6, 1, rt::pick(4, 8));
            _10 = T55_Result::v1(_9);
            return _10;
        }
        _ => {
            rt::unreachable();
        }
    }
    _4 = 0u64;
    _5 = 0usize;
    'b0: {
        'l1: loop {
            _11 = _5 < _1;
            if _11 {
                _12 = rt::Int::mul(_4, 256u64);
                _14 = _5;
                _18 = _3.f1;
                _16 = _3.f0;
                _18 = rt::Int::sub(_18, _14);
                _18 = rt::Int::sub(_18, 1usize);
                _22 = _16.wrapping_add(_14);
                _15 = _22.read();
                _13 = _15 as u64;
                _4 = rt::Int::add(_12, _13);
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _2 = T55_Result::v0(_4);
    return _2;
}

/// `kodecs_rtmp_wire::amf0::impl-Reader-a::properties`
pub unsafe fn f90_properties(mut _0: *mut u8, mut _1: usize) -> T40_Result {
    let mut _3: T0_RefSlice;
    let mut _4: usize;
    let mut _5: T0_RefSlice;
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: T40_Result;
    let mut _9: T6_Value;
    let mut _10: T8_Properties;
    let mut _11: T0_RefSlice;
    let mut _12: *mut u8;
    let mut _13: T0_RefSlice;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: T49_generated_5515cc7a453fbe40;
    let mut _17: T7_RefStr;
    let mut _18: T41_Result;
    let mut _19: *mut u8;
    let mut _20: T7_RefStr;
    let mut _21: T3_Amf0Error;
    let mut _22: T40_Result;
    let mut _23: T6_Value;
    let mut _24: T40_Result;
    let mut _26: *mut u8;
    let mut _27: usize;
    let mut _28: T6_Value;
    let mut _29: T3_Amf0Error;
    let mut _30: T40_Result;
    let mut _31: *mut u8;
    let mut _33: usize;
    let mut _34: u32;
    _3 = _0.cast::<T0_RefSlice>().read();
    'b0: {
        'l1: loop {
            _5 = _0.cast::<T0_RefSlice>().read();
            _4 = f52_len(_5);
            _7 = _0;
            _6 = f154_ends(_7);
            if _6 {
                {
                    let mut storage = core::mem::MaybeUninit::<T49_generated_5515cc7a453fbe40>::uninit();
                    _12 = (&raw mut storage).cast::<u8>();
                    _13 = _3;
                    _15 = f52_len(_3);
                    _14 = rt::Int::sub(_15, _4);
                    _16 = f74_split_at(_13, _14);
                    _12.cast::<T49_generated_5515cc7a453fbe40>().write(_16);
                    _33 = _12.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                    _31 = rt::non_null(_12.cast::<*mut u8>().read());
                    _11 = T0_RefSlice { f0: _31, f1: _33 };
                    _10 = T8_Properties { f0: _11 };
                    _9 = T6_Value::v3(_10);
                    _8 = T40_Result::v0(_9);
                    return _8;
                }
            }
            _19 = _0;
            _18 = f43_string(_19);
            _34 = rt::Enum::variant_of(&_18);
            match _34 as u32 {
                0 => {
                    _20 = rt::field::<_, T7_RefStr>(&_18, 0, 0);
                    _17 = _20;
                }
                1 => {
                    _21 = rt::field::<_, T3_Amf0Error>(&_18, 1, rt::pick(4, 8));
                    _22 = T40_Result::v1(_21);
                    return _22;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _27 = rt::Int::add(_1, 1usize);
            _26 = _0;
            _24 = f42_value(_26, _27);
            _34 = rt::Enum::variant_of(&_24);
            match _34 as u32 {
                0 => {
                    _28 = rt::field::<_, T6_Value>(&_24, 0, 0);
                    _23 = _28;
                }
                1 => {
                    _29 = rt::field::<_, T3_Amf0Error>(&_24, 1, 1);
                    _30 = T40_Result::v1(_29);
                    return _30;
                }
                _ => {
                    rt::unreachable();
                }
            }
        }
    }
    rt::unreachable()
}

/// `kodecs_rtmp_wire::amf0::impl-Reader-a::take`
pub unsafe fn f91_take(mut _0: *mut u8, mut _1: usize) -> T56_Result {
    let mut _2: T56_Result;
    let mut _3: *mut u8;
    let mut _4: T0_RefSlice;
    let mut _5: T53_Option;
    let mut _6: T0_RefSlice;
    let mut _7: T0_RefSlice;
    let mut _8: T0_RefSlice;
    let mut _9: T0_RefSlice;
    let mut _10: T3_Amf0Error;
    let mut _11: *mut u8;
    let mut _13: usize;
    let mut _14: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T53_Option>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _4 = _0.cast::<T0_RefSlice>().read();
        _5 = f79_split_at_checked(_4, _1);
        _3.cast::<T53_Option>().write(_5);
        _14 = <T53_Option as rt::Enum>::variant(_3, true);
        match _14 as u32 {
            1 => {
                _6 = _3.cast::<T0_RefSlice>().read();
                _7 = _3.wrapping_add(rt::pick(8, 16)).cast::<T0_RefSlice>().read();
                _13 = _7.f1;
                _11 = _7.f0;
                _8 = T0_RefSlice { f0: _11, f1: _13 };
                _0.cast::<T0_RefSlice>().write(_8);
                _13 = _6.f1;
                _11 = _6.f0;
                _9 = T0_RefSlice { f0: _11, f1: _13 };
                _2 = T56_Result::v0(_9);
            }
            0 => {
                _10 = T3_Amf0Error::v2();
                _2 = T56_Result::v1(_10);
            }
            _ => {
                rt::unreachable();
            }
        }
    }
    return _2;
}

/// `kodecs_rtmp_wire::amf0::impl-Reader-a::elements`
pub unsafe fn f92_elements(mut _0: *mut u8, mut _1: usize) -> T40_Result {
    let mut _2: T40_Result;
    let mut _3: usize;
    let mut _4: T0_RefSlice;
    let mut _5: usize;
    let mut _6: T0_RefSlice;
    let mut _7: u64;
    let mut _8: T55_Result;
    let mut _9: *mut u8;
    let mut _10: u64;
    let mut _11: T3_Amf0Error;
    let mut _12: T40_Result;
    let mut _13: bool;
    let mut _14: T6_Value;
    let mut _15: T40_Result;
    let mut _17: *mut u8;
    let mut _18: usize;
    let mut _19: T6_Value;
    let mut _20: T3_Amf0Error;
    let mut _21: T40_Result;
    let mut _22: T49_generated_5515cc7a453fbe40;
    let mut _23: T0_RefSlice;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: usize;
    let mut _27: T0_RefSlice;
    let mut _28: T6_Value;
    let mut _29: T2_Values;
    let mut _30: T0_RefSlice;
    let mut _31: *mut u8;
    let mut _33: usize;
    let mut _34: u32;
    _9 = _0;
    _8 = f89_number(_9, 4usize);
    _34 = rt::Enum::variant_of(&_8);
    match _34 as u32 {
        0 => {
            _10 = rt::field::<_, u64>(&_8, 0, 8);
            _7 = _10;
        }
        1 => {
            _11 = rt::field::<_, T3_Amf0Error>(&_8, 1, 1);
            _12 = T40_Result::v1(_11);
            return _12;
        }
        _ => {
            rt::unreachable();
        }
    }
    _3 = rt::exact!(_7, u64, usize);
    _4 = _0.cast::<T0_RefSlice>().read();
    _5 = _3;
    'b0: {
        'l1: loop {
            _13 = _5 > 0usize;
            if _13 {
                _18 = rt::Int::add(_1, 1usize);
                _17 = _0;
                _15 = f42_value(_17, _18);
                _34 = rt::Enum::variant_of(&_15);
                match _34 as u32 {
                    0 => {
                        _19 = rt::field::<_, T6_Value>(&_15, 0, 0);
                        _14 = _19;
                    }
                    1 => {
                        _20 = rt::field::<_, T3_Amf0Error>(&_15, 1, 1);
                        _21 = T40_Result::v1(_20);
                        return _21;
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
                _5 = rt::Int::sub(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _23 = _4;
    _25 = f52_len(_4);
    _27 = _0.cast::<T0_RefSlice>().read();
    _26 = f52_len(_27);
    _24 = rt::Int::sub(_25, _26);
    _22 = f74_split_at(_23, _24);
    _6 = _22.f0;
    _33 = _6.f1;
    _31 = _6.f0;
    _30 = T0_RefSlice { f0: _31, f1: _33 };
    _29 = T2_Values { f0: _30, f1: _3 };
    _28 = T6_Value::v4(_29);
    _2 = T40_Result::v0(_28);
    return _2;
}

/// `core::str::utf8::from_utf8`
pub unsafe fn f93_from_utf8(mut _0: T0_RefSlice) -> T57_Result {
    let mut _1: T57_Result;
    let mut _2: usize;
    let mut _3: T0_RefSlice;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T0_RefSlice;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: u8;
    let mut _11: usize;
    let mut _12: T0_RefSlice;
    let mut _13: usize;
    let mut _14: T49_generated_5515cc7a453fbe40;
    let mut _15: T75_Result;
    let mut _16: T0_RefSlice;
    let mut _17: u32;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: T57_Result;
    let mut _21: T58_Utf8Error;
    let mut _22: usize;
    let mut _23: usize;
    let mut _24: T7_RefStr;
    let mut _25: T0_RefSlice;
    let mut _26: *mut u8;
    let mut _28: usize;
    let mut _29: u32;
    let mut _32: *mut u8;
    _28 = _0.f1;
    _26 = _0.f0;
    _3 = T0_RefSlice { f0: _26, f1: _28 };
    _2 = f155_skip_valid(_3);
    'b0: {
        'l1: loop {
            _5 = _2;
            _6 = f52_len(_0);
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
                    _12 = T0_RefSlice { f0: _26, f1: _28 };
                    _13 = rt::Int::add(_2, 1usize);
                    _11 = f156_skip_ascii(_12, _13);
                    _2 = _11;
                    continue 'l1;
                }
                _14 = f74_split_at(_0, _2);
                _7 = _14.f1;
                _28 = _7.f1;
                _26 = _7.f0;
                _16 = T0_RefSlice { f0: _26, f1: _28 };
                _15 = f157_decode(_16);
                _29 = rt::Enum::variant_of(&_15);
                match _29 as u32 {
                    0 => {
                        _17 = rt::field::<_, u32>(&_15, 0, 4);
                        _18 = f158_len_utf8(_17);
                        _2 = rt::Int::add(_2, _18);
                    }
                    1 => {
                        _19 = rt::field::<_, usize>(&_15, 1, rt::pick(4, 8));
                        _22 = _2;
                        _23 = f52_len(_7);
                        _21 = f159_new(_22, _19, _23);
                        _20 = T57_Result::v1(_21);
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
    _25 = T0_RefSlice { f0: _26, f1: _28 };
    _24 = T7_RefStr { f0: _25 };
    _1 = T57_Result::v0(_24);
    return _1;
}

/// `core::cmp::are_equal<u8, impl core::cmp::scalars::impl-PartialEq-for-u8>`
#[inline(always)]
pub unsafe fn f94_are_equal(mut _0: T0_RefSlice, mut _1: T0_RefSlice) -> bool {
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T76_Result;
    let mut _6: T0_RefSlice;
    let mut _7: T0_RefSlice;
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
            _6 = T0_RefSlice { f0: _19, f1: _21 };
            _21 = _1.f1;
            _19 = _1.f0;
            _7 = T0_RefSlice { f0: _19, f1: _21 };
            _5 = f160_eq_in_bulk(_6, _7);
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
    _3 = f52_len(_0);
    _11 = f52_len(_1);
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
                _14 = f161_eq(_15, _17);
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

/// `alloc::vec::buffer::doubled`
#[inline]
pub unsafe fn f95_doubled(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    _3 = rt::Int::mul(2usize, _0);
    _4 = f162_least_capacity(_1);
    _2 = f163_max(_3, _4);
    return _2;
}

/// `alloc::vec::buffer::grow_to<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f96_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T14_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T14_Global;
    _5 = size_of::<u8>();
    _6 = align_of::<u8>();
    {
        let mut storage = core::mem::MaybeUninit::<T14_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T14_Global>().read();
        _7.cast::<T14_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f164_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T14_Global>().read();
        _0.cast::<T14_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<u8>`
#[inline]
pub unsafe fn f97_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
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

/// `core::num::bits::impl-u64-2::swap_bytes`
#[inline]
pub unsafe fn f98_swap_bytes(mut _0: u64) -> u64 {
    let mut _1: u64;
    _1 = _0.swap_bytes();
    return _1;
}

/// `core::num::bits::impl-u64-3::to_le_bytes`
#[inline]
pub unsafe fn f99_to_le_bytes(mut _0: u64) -> [u8; 8] {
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
        _5 = f165_store_u64(_6, _0);
        _4 = _5 == 1u16;
        if _4 {
            _1 = _2.cast::<[u8; 8]>().read();
        } else {
            _1 = f166_scatter(_0);
        }
    }
    return _1;
}

/// `core::slice::slots::clones_in_bulk<u8, impl core::clone::impl-Clone-for-T<u8>>`
#[inline]
pub unsafe fn f100_clones_in_bulk() -> bool {
    let mut _0: bool;
    let mut _1: T77_MutSlice;
    let mut _3: T77_MutSlice;
    let mut _4: T0_RefSlice;
    let mut _5: T0_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    _1 = f167_empty_mut();
    _5 = f168_empty();
    _8 = _5.f1;
    _6 = _5.f0;
    _4 = T0_RefSlice { f0: _6, f1: _8 };
    _8 = _1.f1;
    _6 = _1.f0;
    _3 = T77_MutSlice { f0: _6, f1: _8 };
    _0 = f169_clone_in_bulk(_3, _4);
    return _0;
}

/// `alloc::vec::gap::replace_with<alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>, core::slice::RefSlice<u8>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>>`
#[inline]
pub unsafe fn f101_replace_with(mut _0: *mut u8, mut _1: T59_closure_1) -> () {
    let mut _2: *mut u8;
    let mut _3: T12_Vec;
    let mut _4: T59_closure_1;
    let mut _5: T12_Vec;
    let mut _6: *mut u8;
    let mut _7: ();
    _2 = _0;
    _4 = _1;
    _6 = _2;
    _5 = _6.cast::<T12_Vec>().read();
    _3 = f170_apply(_4, _5);
    _2.cast::<T12_Vec>().write(_3);
    _7 = ();
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::append_clones<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
#[inline]
pub unsafe fn f102_append_clones(mut _0: *mut u8, mut _1: T0_RefSlice) -> () {
    let mut _2: usize;
    let mut _4: *mut u8;
    let mut _5: T0_RefSlice;
    let mut _6: ();
    let mut _7: *mut u8;
    let mut _9: usize;
    _2 = f52_len(_1);
    _9 = _1.f1;
    _7 = _1.f0;
    _5 = T0_RefSlice { f0: _7, f1: _9 };
    _4 = _0;
    _6 = f171_clone_into_spare(_4, _5, _2);
    return ();
}

/// `core::str::impl-RefStr-a::len`
#[inline]
pub unsafe fn f103_len(mut _0: T7_RefStr) -> usize {
    let mut _1: usize;
    let mut _2: T0_RefSlice;
    _2 = _0.f0;
    _1 = f52_len(_2);
    return _1;
}

/// `core::convert::fallible::impl-TryFrom-usize-for-u16::try_from`
#[inline]
pub unsafe fn f104_try_from(mut _0: usize) -> T60_Result {
    let mut _1: T60_Result;
    let mut _2: u16;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T61_TryFromIntError;
    _2 = _0 as u16;
    _5 = _2 as usize;
    _4 = _5 == _0;
    _3 = _4 & true;
    if _3 {
        _1 = T60_Result::v0(_2);
    } else {
        _6 = f172_overflow(_0);
        _1 = T60_Result::v1(_6);
    }
    return _1;
}

/// `core::num::bytes::impl-u16::to_be_bytes`
#[inline]
pub unsafe fn f105_to_be_bytes(mut _0: u16) -> [u8; 2] {
    let mut _1: [u8; 2];
    let mut _2: u16;
    _2 = f173_swap_bytes(_0);
    _1 = f174_to_le_bytes(_2);
    return _1;
}

/// `kodecs_rtmp_wire::amf0::encode_object::promoted-0`
pub static S0_promoted_0: rt::Static<[u8; 3]> = rt::Static::new(unsafe { [0u8, 0u8, 9u8] });

/// `core::convert::fallible::impl-TryFrom-usize-for-u32::try_from`
#[inline]
pub unsafe fn f106_try_from(mut _0: usize) -> T63_Result {
    let mut _1: T63_Result;
    let mut _2: u32;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T61_TryFromIntError;
    _2 = _0 as u32;
    _5 = _2 as usize;
    _4 = _5 == _0;
    _3 = _4 & true;
    if _3 {
        _1 = T63_Result::v0(_2);
    } else {
        _6 = f172_overflow(_0);
        _1 = T63_Result::v1(_6);
    }
    return _1;
}

/// `core::result::impl-Result-T-E::unwrap_or<u32, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u32>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
#[inline]
pub unsafe fn f107_unwrap_or(mut _0: T63_Result, mut _1: u32) -> u32 {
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
        let mut storage = core::mem::MaybeUninit::<T63_Result>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<u32>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _6 = false;
            _7 = false;
            _2.cast::<T63_Result>().write(_0);
            _7 = true;
            _3.cast::<u32>().write(_1);
            _6 = true;
            _11 = <T63_Result as rt::Enum>::variant(_2, true);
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
                _12 = f175_drop(_8);
            }
            _6 = false;
            if _7 {
                _8 = _2;
                _12 = f176_drop(_8);
            }
            _7 = false;
            return _4;
        }
    }
    rt::unreachable()
}

/// `alloc::alloc::allocate<u8>`
pub unsafe fn f108_allocate(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    _3 = f177_checked_size(_0);
    _4 = align_of::<u8>();
    _2 = f178_allocate_bytes(_3, _4);
    _1 = _2;
    return _1;
}

/// `alloc::vec::buffer::dangling_address<u8>`
#[inline]
pub unsafe fn f109_dangling_address() -> usize {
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

/// `kodecs_rtmp_wire::handshake::server_offset`
pub unsafe fn f110_server_offset(mut _0: T0_RefSlice) -> usize {
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: u8;
    let mut _15: u8;
    let mut _16: u8;
    let mut _17: u8;
    let mut _18: *mut u8;
    let mut _20: usize;
    let mut _24: *mut u8;
    _7 = 772usize;
    _20 = _0.f1;
    _18 = _0.f0;
    _20 = rt::Int::sub(_20, _7);
    _20 = rt::Int::sub(_20, 1usize);
    _24 = _18.wrapping_add(_7);
    _14 = _24.read();
    _6 = _14 as usize;
    _9 = 773usize;
    _20 = _0.f1;
    _18 = _0.f0;
    _20 = rt::Int::sub(_20, _9);
    _20 = rt::Int::sub(_20, 1usize);
    _24 = _18.wrapping_add(_9);
    _15 = _24.read();
    _8 = _15 as usize;
    _5 = rt::Int::add(_6, _8);
    _11 = 774usize;
    _20 = _0.f1;
    _18 = _0.f0;
    _20 = rt::Int::sub(_20, _11);
    _20 = rt::Int::sub(_20, 1usize);
    _24 = _18.wrapping_add(_11);
    _16 = _24.read();
    _10 = _16 as usize;
    _4 = rt::Int::add(_5, _10);
    _13 = 775usize;
    _20 = _0.f1;
    _18 = _0.f0;
    _20 = rt::Int::sub(_20, _13);
    _20 = rt::Int::sub(_20, 1usize);
    _24 = _18.wrapping_add(_13);
    _17 = _24.read();
    _12 = _17 as usize;
    _3 = rt::Int::add(_4, _12);
    _2 = rt::Int::rem(_3, 728usize);
    _1 = rt::Int::add(_2, 776usize);
    return _1;
}

/// `kodecs_rtmp_wire::handshake::client_offset`
pub unsafe fn f111_client_offset(mut _0: T0_RefSlice) -> usize {
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: u8;
    let mut _15: u8;
    let mut _16: u8;
    let mut _17: u8;
    let mut _18: *mut u8;
    let mut _20: usize;
    let mut _24: *mut u8;
    _7 = 8usize;
    _20 = _0.f1;
    _18 = _0.f0;
    _20 = rt::Int::sub(_20, _7);
    _20 = rt::Int::sub(_20, 1usize);
    _24 = _18.wrapping_add(_7);
    _14 = _24.read();
    _6 = _14 as usize;
    _9 = 9usize;
    _20 = _0.f1;
    _18 = _0.f0;
    _20 = rt::Int::sub(_20, _9);
    _20 = rt::Int::sub(_20, 1usize);
    _24 = _18.wrapping_add(_9);
    _15 = _24.read();
    _8 = _15 as usize;
    _5 = rt::Int::add(_6, _8);
    _11 = 10usize;
    _20 = _0.f1;
    _18 = _0.f0;
    _20 = rt::Int::sub(_20, _11);
    _20 = rt::Int::sub(_20, 1usize);
    _24 = _18.wrapping_add(_11);
    _16 = _24.read();
    _10 = _16 as usize;
    _4 = rt::Int::add(_5, _10);
    _13 = 11usize;
    _20 = _0.f1;
    _18 = _0.f0;
    _20 = rt::Int::sub(_20, _13);
    _20 = rt::Int::sub(_20, 1usize);
    _24 = _18.wrapping_add(_13);
    _17 = _24.read();
    _12 = _17 as usize;
    _3 = rt::Int::add(_4, _12);
    _2 = rt::Int::rem(_3, 728usize);
    _1 = rt::Int::add(_2, 12usize);
    return _1;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-RangeTo-usize::index<u8>`
#[inline]
pub unsafe fn f112_index(mut _0: T64_RangeTo, mut _1: T0_RefSlice) -> T0_RefSlice {
    let mut _2: T0_RefSlice;
    let mut _3: T0_RefSlice;
    let mut _4: *mut u8;
    let mut _5: T0_RefSlice;
    let mut _6: usize;
    let mut _7: T49_generated_5515cc7a453fbe40;
    let mut _8: *mut u8;
    let mut _10: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T49_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = _1;
        _6 = _0.f0;
        _7 = f74_split_at(_5, _6);
        _4.cast::<T49_generated_5515cc7a453fbe40>().write(_7);
        _10 = _4.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _8 = rt::non_null(_4.cast::<*mut u8>().read());
        _3 = T0_RefSlice { f0: _8, f1: _10 };
    }
    _10 = _3.f1;
    _8 = _3.f0;
    _2 = T0_RefSlice { f0: _8, f1: _10 };
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-RangeFrom-usize::index<u8>`
#[inline]
pub unsafe fn f113_index(mut _0: T65_RangeFrom, mut _1: T0_RefSlice) -> T0_RefSlice {
    let mut _2: T0_RefSlice;
    let mut _3: T0_RefSlice;
    let mut _4: *mut u8;
    let mut _5: T0_RefSlice;
    let mut _6: usize;
    let mut _7: T49_generated_5515cc7a453fbe40;
    let mut _8: *mut u8;
    let mut _10: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T49_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = _1;
        _6 = _0.f0;
        _7 = f74_split_at(_5, _6);
        _4.cast::<T49_generated_5515cc7a453fbe40>().write(_7);
        _10 = _4.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
        _8 = rt::non_null(_4.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
        _3 = T0_RefSlice { f0: _8, f1: _10 };
    }
    _10 = _3.f1;
    _8 = _3.f0;
    _2 = T0_RefSlice { f0: _8, f1: _10 };
    return _2;
}

/// `kodecs_rtmp_wire::handshake::sign`
pub unsafe fn f114_sign(mut _0: T17_Side, mut _1: T0_RefSlice, mut _2: T0_RefSlice) -> [u8; 32] {
    let mut _3: [u8; 32];
    let mut _4: T0_RefSlice;
    let mut _5: T0_RefSlice;
    let mut _6: T0_RefSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T64_RangeTo;
    let mut _11: T0_RefSlice;
    let mut _12: T0_RefSlice;
    let mut _13: T0_RefSlice;
    let mut _14: T0_RefSlice;
    let mut _15: T0_RefSlice;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: T64_RangeTo;
    let mut _20: T0_RefSlice;
    let mut _21: T0_RefSlice;
    let mut _22: *mut u8;
    let mut _24: usize;
    let mut _25: u32;
    _25 = rt::Enum::variant_of(&_0);
    match _25 as u32 {
        0 => {
            _8 = S5_constant_value.get();
            _7 = _8;
            _9 = _7;
            _24 = 68usize;
            _6 = T0_RefSlice { f0: _9, f1: _24 };
            _10 = T64_RangeTo { f0: 36usize };
            _5 = f112_index(_10, _6);
            _24 = _5.f1;
            _22 = _5.f0;
            _4 = T0_RefSlice { f0: _22, f1: _24 };
            _24 = _1.f1;
            _22 = _1.f0;
            _11 = T0_RefSlice { f0: _22, f1: _24 };
            _24 = _2.f1;
            _22 = _2.f0;
            _12 = T0_RefSlice { f0: _22, f1: _24 };
            _3 = f119_hmac(_4, _11, _12);
        }
        1 => {
            _17 = S6_constant_value.get();
            _16 = _17;
            _18 = _16;
            _24 = 62usize;
            _15 = T0_RefSlice { f0: _18, f1: _24 };
            _19 = T64_RangeTo { f0: 30usize };
            _14 = f112_index(_19, _15);
            _24 = _14.f1;
            _22 = _14.f0;
            _13 = T0_RefSlice { f0: _22, f1: _24 };
            _24 = _1.f1;
            _22 = _1.f0;
            _20 = T0_RefSlice { f0: _22, f1: _24 };
            _24 = _2.f1;
            _22 = _2.f0;
            _21 = T0_RefSlice { f0: _22, f1: _24 };
            _3 = f119_hmac(_13, _20, _21);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _3;
}

/// `kodecs_rtmp_wire::handshake::impl-Side::other`
pub unsafe fn f115_other(mut _0: T17_Side) -> T17_Side {
    let mut _1: T17_Side;
    let mut _5: u32;
    _5 = rt::Enum::variant_of(&_0);
    match _5 as u32 {
        0 => {
            _1 = T17_Side::v1();
        }
        1 => {
            _1 = T17_Side::v0();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `kodecs_rtmp_wire::handshake::digest_of`
pub unsafe fn f116_digest_of(mut _0: T17_Side, mut _1: T0_RefSlice) -> T67_Option {
    let mut _2: T67_Option;
    let mut _3: T67_Option;
    let mut _4: T17_Side;
    let mut _5: T0_RefSlice;
    let mut _6: usize;
    let mut _7: T0_RefSlice;
    let mut _8: [u8; 32];
    let mut _9: T17_Side;
    let mut _10: T0_RefSlice;
    let mut _11: usize;
    let mut _12: T0_RefSlice;
    let mut _13: *mut u8;
    let mut _15: usize;
    let mut _16: u32;
    _4 = _0;
    _15 = _1.f1;
    _13 = _1.f0;
    _5 = T0_RefSlice { f0: _13, f1: _15 };
    _15 = _1.f1;
    _13 = _1.f0;
    _7 = T0_RefSlice { f0: _13, f1: _15 };
    _6 = f111_client_offset(_7);
    _3 = f179_digest_at(_4, _5, _6);
    _16 = rt::Enum::variant_of(&_3);
    match _16 as u32 {
        1 => {
            _8 = rt::field::<_, [u8; 32]>(&_3, 1, 1);
            _2 = T67_Option::v1(_8);
        }
        0 => {
            _9 = _0;
            _15 = _1.f1;
            _13 = _1.f0;
            _10 = T0_RefSlice { f0: _13, f1: _15 };
            _15 = _1.f1;
            _13 = _1.f0;
            _12 = T0_RefSlice { f0: _13, f1: _15 };
            _11 = f110_server_offset(_12);
            _2 = f179_digest_at(_9, _10, _11);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-Range-usize::index<u8>`
#[inline]
pub unsafe fn f117_index(mut _0: T66_Range, mut _1: T0_RefSlice) -> T0_RefSlice {
    let mut _2: T0_RefSlice;
    let mut _3: T0_RefSlice;
    let mut _4: T0_RefSlice;
    let mut _5: T0_RefSlice;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _10: usize;
    _10 = _1.f1;
    _8 = _1.f0;
    _5 = T0_RefSlice { f0: _8, f1: _10 };
    _6 = _0.f0;
    _7 = _0.f1;
    _4 = f180_between(_5, _6, _7);
    _10 = _4.f1;
    _8 = _4.f0;
    _3 = T0_RefSlice { f0: _8, f1: _10 };
    _10 = _3.f1;
    _8 = _3.f0;
    _2 = T0_RefSlice { f0: _8, f1: _10 };
    return _2;
}

/// `kodecs_rtmp_wire::handshake::sign_answer`
pub unsafe fn f118_sign_answer(mut _0: T17_Side, mut _1: T0_RefSlice) -> [u8; 32] {
    let mut _2: [u8; 32];
    let mut _3: T0_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T0_RefSlice;
    let mut _8: T0_RefSlice;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T0_RefSlice;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: T0_RefSlice;
    let mut _17: T0_RefSlice;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _23: usize;
    let mut _24: u32;
    _24 = rt::Enum::variant_of(&_0);
    match _24 as u32 {
        0 => {
            _6 = S5_constant_value.get();
            _5 = _6;
            _4 = _5;
            _23 = 68usize;
            _3 = T0_RefSlice { f0: _4, f1: _23 };
            _23 = _1.f1;
            _21 = _1.f0;
            _7 = T0_RefSlice { f0: _21, f1: _23 };
            _11 = S7_promoted_0.get();
            _10 = _11;
            _9 = _10;
            _23 = 0usize;
            _8 = T0_RefSlice { f0: _9, f1: _23 };
            _2 = f119_hmac(_3, _7, _8);
        }
        1 => {
            _15 = S6_constant_value.get();
            _14 = _15;
            _13 = _14;
            _23 = 62usize;
            _12 = T0_RefSlice { f0: _13, f1: _23 };
            _23 = _1.f1;
            _21 = _1.f0;
            _16 = T0_RefSlice { f0: _21, f1: _23 };
            _20 = S8_promoted_1.get();
            _19 = _20;
            _18 = _19;
            _23 = 0usize;
            _17 = T0_RefSlice { f0: _18, f1: _23 };
            _2 = f119_hmac(_12, _16, _17);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `kodecs_rtmp_wire::handshake::impl-Handshake::answer::promoted-0`
pub static S1_promoted_0: rt::Static<[u8; 0]> = rt::Static::new(unsafe { [] });

/// `kodecs_rtmp_wire::sha256::hmac`
pub unsafe fn f119_hmac(mut _0: T0_RefSlice, mut _1: T0_RefSlice, mut _2: T0_RefSlice) -> [u8; 32] {
    let mut _3: [u8; 32];
    let mut _4: *mut u8;
    let mut _5: T0_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: T0_RefSlice;
    let mut _12: [u8; 32];
    let mut _13: [u8; 32];
    let mut _14: bool;
    let mut _15: usize;
    let mut _16: *mut u8;
    let mut _17: T0_RefSlice;
    let mut _18: T78_Sha256;
    let mut _19: T78_Sha256;
    let mut _20: bool;
    let mut _21: usize;
    let mut _22: u8;
    let mut _23: bool;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: usize;
    let mut _28: *mut u8;
    let mut _29: u8;
    let mut _30: ();
    let mut _32: *mut u8;
    let mut _33: u8;
    let mut _34: ();
    let mut _36: *mut u8;
    let mut _37: T0_RefSlice;
    let mut _38: ();
    let mut _40: *mut u8;
    let mut _41: T0_RefSlice;
    let mut _42: ();
    let mut _44: *mut u8;
    let mut _45: T0_RefSlice;
    let mut _46: *mut u8;
    let mut _47: *mut u8;
    let mut _48: *mut u8;
    let mut _49: ();
    let mut _50: T78_Sha256;
    let mut _51: [u8; 32];
    let mut _52: T78_Sha256;
    let mut _53: *mut u8;
    let mut _55: usize;
    let mut _59: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 32]>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T78_Sha256>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T78_Sha256>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _10 = f52_len(_0);
                _9 = _10 > 64usize;
                if _9 {
                    _55 = _0.f1;
                    _53 = _0.f0;
                    _11 = T0_RefSlice { f0: _53, f1: _55 };
                    _12 = f181_hash(_11);
                    _4.cast::<[u8; 32]>().write(_12);
                } else {
                    _13 = [0u8; 32];
                    _4.cast::<[u8; 32]>().write(_13);
                }
                _15 = f52_len(_0);
                _14 = _15 > 64usize;
                if _14 {
                    _16 = _4;
                    _5 = f182_as_slice(_16);
                } else {
                    _17 = _0;
                    _55 = _17.f1;
                    _53 = _17.f0;
                    _5 = T0_RefSlice { f0: _53, f1: _55 };
                }
                _18 = f183_new();
                _6.cast::<T78_Sha256>().write(_18);
                _19 = f183_new();
                _7.cast::<T78_Sha256>().write(_19);
                _8 = 0usize;
                'b0: {
                    'l1: loop {
                        _21 = _8;
                        _20 = _21 < 64usize;
                        if _20 {
                            _24 = _8;
                            _25 = f52_len(_5);
                            _23 = _24 < _25;
                            if _23 {
                                _26 = _8;
                                _55 = _5.f1;
                                _53 = _5.f0;
                                _55 = rt::Int::sub(_55, _26);
                                _55 = rt::Int::sub(_55, 1usize);
                                _59 = _53.wrapping_add(_26);
                                _22 = _59.read();
                            } else {
                                _22 = 0u8;
                            }
                            _29 = _22 ^ 54u8;
                            _28 = _6;
                            _30 = f184_push(_28, _29);
                            _33 = _22 ^ 92u8;
                            _32 = _7;
                            _34 = f184_push(_32, _33);
                            _8 = rt::Int::add(_8, 1usize);
                        } else {
                            break 'b0;
                        }
                    }
                }
                _6.wrapping_add(104).cast::<u64>().write(64u64);
                _7.wrapping_add(104).cast::<u64>().write(64u64);
                _55 = _1.f1;
                _53 = _1.f0;
                _37 = T0_RefSlice { f0: _53, f1: _55 };
                _36 = _6;
                _38 = f185_update(_36, _37);
                _55 = _2.f1;
                _53 = _2.f0;
                _41 = T0_RefSlice { f0: _53, f1: _55 };
                _40 = _6;
                _42 = f185_update(_40, _41);
                {
                    let mut storage = core::mem::MaybeUninit::<[u8; 32]>::uninit();
                    _48 = (&raw mut storage).cast::<u8>();
                    _50 = _6.cast::<T78_Sha256>().read();
                    _51 = f186_finish(_50);
                    _48.cast::<[u8; 32]>().write(_51);
                    _47 = _48;
                    _46 = _47;
                    _55 = 32usize;
                    _45 = T0_RefSlice { f0: _46, f1: _55 };
                    _44 = _7;
                    _49 = f185_update(_44, _45);
                }
                _52 = _7.cast::<T78_Sha256>().read();
                _3 = f186_finish(_52);
            }
        }
    }
    return _3;
}

/// `alloc::vec::editing::impl-Vec-T-A::split_off::string-0`
pub static S2_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `core::panicking::abort`
#[inline(never)]
pub unsafe fn f120_abort(mut _0: T7_RefStr, mut _1: T42_Location) -> T68_generated_7f443bcd057b90f4 {
    let mut _2: T68_generated_7f443bcd057b90f4;
    let mut _3: T7_RefStr;
    let mut _4: T0_RefSlice;
    let mut _5: T0_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T42_Location;
    let mut _11: T79_LocationText;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T79_LocationText>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T42_Location>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _3 = _0;
            _10 = f187_aborting_caller(_1);
            _9.cast::<T42_Location>().write(_10);
            _8 = _9;
            _11 = f188_text(_8);
            _7.cast::<T79_LocationText>().write(_11);
            _6 = _7;
            _5 = f189_as_bytes(_6);
            _14 = _5.f1;
            _12 = _5.f0;
            _4 = T0_RefSlice { f0: _12, f1: _14 };
            _2 = f190_abort_at(_3, _4);
        }
    }
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::allocator<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f121_allocator(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    _1 = _0.wrapping_add(rt::pick(12, 24));
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::with_capacity_in<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f122_with_capacity_in(mut _0: usize, mut _1: T14_Global) -> T12_Vec {
    let mut _2: *mut u8;
    let mut _3: T12_Vec;
    let mut _4: T80_Result;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T13_Header;
    let mut _8: T14_Global;
    let mut _9: T68_generated_7f443bcd057b90f4;
    let mut _13: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T14_Global>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T14_Global>().write(_1);
        _5 = _2;
        _4 = f191_allocate_in(_5, _0);
        _13 = rt::Enum::variant_of(&_4);
        match _13 as u32 {
            0 => {
                _6 = rt::field::<_, *mut u8>(&_4, 0, 0);
                _7 = T13_Header { f0: _6, f1: _0, f2: 0usize };
                _8 = _2.cast::<T14_Global>().read();
                _3 = T12_Vec { f0: _7, f1: _8 };
            }
            1 => {
                _9 = f192_out_of_memory();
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

/// `alloc::vec::editing::impl-Vec-T-A::move_tail<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f123_move_tail(mut _0: *mut u8, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: ();
    _5 = _2;
    _4 = _0;
    _6 = f193_move_tail_to(_4, _1, _5);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<u8>>`
pub unsafe fn f124_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f194_drops_nothing();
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
                _12 = f97_slot(_5, _6);
                _14 = _12;
                _13 = f195_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f125_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _8 = f196_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<alloc::alloc::Global>`
#[inline]
pub unsafe fn f126_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::buffer::dangling_address<kodecs_rtmp_wire::chunk::Stream>`
#[inline]
pub unsafe fn f127_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T44_Stream>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `kodecs_rtmp_wire::chunk::impl-Decoder::read_header`
pub unsafe fn f128_read_header(mut _0: *mut u8) -> T70_Result {
    let mut _1: T70_Result;
    let mut _2: *mut u8;
    let mut _3: u8;
    let mut _4: u32;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: bool;
    let mut _8: T0_RefSlice;
    let mut _9: T0_RefSlice;
    let mut _10: T0_RefSlice;
    let mut _11: *mut u8;
    let mut _12: T65_RangeFrom;
    let mut _13: usize;
    let mut _14: T82_Reader;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: T83_Option;
    let mut _18: T70_Result;
    let mut _19: *mut u8;
    let mut _20: T46_Option;
    let mut _21: bool;
    let mut _22: bool;
    let mut _23: *mut u8;
    let mut _24: usize;
    let mut _25: *mut u8;
    let mut _26: T70_Result;
    let mut _27: T30_ChunkError;
    let mut _28: T36_Header;
    let mut _29: usize;
    let mut _30: bool;
    let mut _31: *mut u8;
    let mut _32: T72_RefSlice;
    let mut _33: *mut u8;
    let mut _34: usize;
    let mut _35: bool;
    let mut _36: T36_Header;
    let mut _37: T72_RefSlice;
    let mut _38: *mut u8;
    let mut _39: usize;
    let mut _40: bool;
    let mut _41: T70_Result;
    let mut _42: T30_ChunkError;
    let mut _43: bool;
    let mut _44: bool;
    let mut _46: *mut u8;
    let mut _47: bool;
    let mut _48: *mut u8;
    let mut _49: T70_Result;
    let mut _50: usize;
    let mut _51: usize;
    let mut _52: *mut u8;
    let mut _53: usize;
    let mut _54: T0_RefSlice;
    let mut _55: usize;
    let mut _56: T36_Header;
    let mut _57: T47_MutSlice;
    let mut _58: *mut u8;
    let mut _59: usize;
    let mut _60: usize;
    let mut _61: *mut u8;
    let mut _63: *mut u8;
    let mut _64: T44_Stream;
    let mut _65: T36_Header;
    let mut _66: T45_Option;
    let mut _67: ();
    let mut _68: T24_Stage;
    let mut _69: *mut u8;
    let mut _71: usize;
    let mut _72: u32;
    let mut _75: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T82_Reader>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T46_Option>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T36_Header>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _11 = _0.wrapping_add(rt::pick(28, 56));
                _10 = f85_deref(_11);
                _13 = _0.wrapping_add(rt::pick(40, 80)).cast::<usize>().read();
                _12 = T65_RangeFrom { f0: _13 };
                _9 = f113_index(_12, _10);
                _71 = _9.f1;
                _69 = _9.f0;
                _8 = T0_RefSlice { f0: _69, f1: _71 };
                _14 = T82_Reader { f0: _8 };
                _2.cast::<T82_Reader>().write(_14);
                'b0: {
                    'b1: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T83_Option>::uninit();
                            _15 = (&raw mut storage).cast::<u8>();
                            _16 = _2;
                            _17 = f197_basic(_16);
                            _15.cast::<T83_Option>().write(_17);
                            _72 = <T83_Option as rt::Enum>::variant(_15, true);
                            match _72 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b1;
                                }
                            }
                            _3 = _15.wrapping_add(4).read();
                            _4 = _15.wrapping_add(8).cast::<u32>().read();
                        }
                        break 'b0;
                    }
                    _18 = T70_Result::v0(false);
                    return _18;
                }
                _19 = _0.wrapping_add(rt::pick(8, 16));
                _20 = f66_find(_19, _4);
                _5.cast::<T46_Option>().write(_20);
                'b2: {
                    'b3: {
                        _23 = _5;
                        _21 = f198_is_none(_23);
                        if _21 {
                        } else {
                            break 'b3;
                        }
                        _25 = _0.wrapping_add(rt::pick(8, 16));
                        _24 = f132_len(_25);
                        _22 = _24 >= 256usize;
                        if _22 {
                        } else {
                            break 'b3;
                        }
                        _27 = T30_ChunkError::v1();
                        _26 = T70_Result::v1(_27);
                        return _26;
                    }
                }
                _28 = T36_Header { f0: 0u32, f1: 0u32, f2: 0u32, f3: 0u8, f4: 0u32 };
                _6.cast::<T36_Header>().write(_28);
                _7 = false;
                'b4: {
                    'b5: {
                        _72 = <T46_Option as rt::Enum>::variant(_5, true);
                        match _72 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b5;
                            }
                        }
                        _29 = _5.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                        _33 = _0.wrapping_add(rt::pick(8, 16));
                        _32 = f133_deref(_33);
                        _34 = _29;
                        _71 = _32.f1;
                        _69 = _32.f0;
                        _71 = rt::Int::sub(_71, _34);
                        _71 = rt::Int::sub(_71, 1usize);
                        _75 = _69.cast::<T44_Stream>().wrapping_add(_34).cast::<u8>();
                        _31 = _75.wrapping_add(24);
                        _30 = f199_is_some(_31);
                        _7 = _30;
                        _35 = _3 != 0u8;
                        if _35 {
                            _38 = _0.wrapping_add(rt::pick(8, 16));
                            _37 = f133_deref(_38);
                            _39 = _29;
                            _71 = _37.f1;
                            _69 = _37.f0;
                            _71 = rt::Int::sub(_71, _39);
                            _71 = rt::Int::sub(_71, 1usize);
                            _75 = _69.cast::<T44_Stream>().wrapping_add(_39).cast::<u8>();
                            _36 = _75.wrapping_add(4).cast::<T36_Header>().read();
                            _6.cast::<T36_Header>().write(_36);
                        }
                        break 'b4;
                    }
                    _40 = _3 != 0u8;
                    if _40 {
                        _42 = T30_ChunkError::v0(_4);
                        _41 = T70_Result::v1(_42);
                        return _41;
                    }
                }
                _47 = _7;
                _48 = _6;
                _46 = _2;
                _44 = f200_header(_46, _3, _47, _48);
                _43 = !_44;
                if _43 {
                    _49 = T70_Result::v0(false);
                    return _49;
                }
                _52 = _0.wrapping_add(rt::pick(28, 56));
                _51 = f57_len(_52);
                _54 = _2.cast::<T0_RefSlice>().read();
                _53 = f52_len(_54);
                _50 = rt::Int::sub(_51, _53);
                _0.wrapping_add(rt::pick(40, 80)).cast::<usize>().write(_50);
                _72 = <T46_Option as rt::Enum>::variant(_5, true);
                match _72 as u32 {
                    1 => {
                        _55 = _5.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                        _56 = _6.cast::<T36_Header>().read();
                        _58 = _0.wrapping_add(rt::pick(8, 16));
                        _57 = f67_deref_mut(_58);
                        _59 = _55;
                        _71 = _57.f1;
                        _69 = _57.f0;
                        _71 = rt::Int::sub(_71, _59);
                        _71 = rt::Int::sub(_71, 1usize);
                        _75 = _69.cast::<T44_Stream>().wrapping_add(_59).cast::<u8>();
                        _75.wrapping_add(4).cast::<T36_Header>().write(_56);
                        _0.wrapping_add(rt::pick(20, 40)).cast::<usize>().write(_55);
                    }
                    0 => {
                        _61 = _0.wrapping_add(rt::pick(8, 16));
                        _60 = f132_len(_61);
                        _0.wrapping_add(rt::pick(20, 40)).cast::<usize>().write(_60);
                        _65 = _6.cast::<T36_Header>().read();
                        _66 = T45_Option::v0();
                        _64 = T44_Stream { f0: _4, f1: _65, f2: _66 };
                        _63 = _0.wrapping_add(rt::pick(8, 16));
                        _67 = f201_push(_63, _64);
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
                _68 = T24_Stage::v1();
                _0.wrapping_add(rt::pick(4, 8)).cast::<T24_Stage>().write(_68);
                _1 = T70_Result::v0(true);
            }
        }
    }
    return _1;
}

/// `kodecs_rtmp_wire::chunk::impl-Decoder::read_data`
pub unsafe fn f129_read_data(mut _0: *mut u8) -> T71_Result {
    let mut _1: T71_Result;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _10: T72_RefSlice;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: T36_Header;
    let mut _14: u32;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: bool;
    let mut _18: bool;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: T71_Result;
    let mut _22: T30_ChunkError;
    let mut _23: u32;
    let mut _24: usize;
    let mut _25: *mut u8;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: bool;
    let mut _30: bool;
    let mut _31: usize;
    let mut _32: T71_Result;
    let mut _33: T30_ChunkError;
    let mut _34: bool;
    let mut _35: usize;
    let mut _36: usize;
    let mut _37: *mut u8;
    let mut _38: usize;
    let mut _39: T71_Result;
    let mut _40: T69_Step;
    let mut _41: T12_Vec;
    let mut _42: T45_Option;
    let mut _43: T47_MutSlice;
    let mut _44: *mut u8;
    let mut _45: usize;
    let mut _46: *mut u8;
    let mut _47: T43_Assembly;
    let mut _48: T12_Vec;
    let mut _49: *mut u8;
    let mut _50: ();
    let mut _52: *mut u8;
    let mut _53: T0_RefSlice;
    let mut _54: T0_RefSlice;
    let mut _55: T0_RefSlice;
    let mut _56: *mut u8;
    let mut _57: T66_Range;
    let mut _58: usize;
    let mut _59: usize;
    let mut _60: ();
    let mut _61: usize;
    let mut _62: usize;
    let mut _63: usize;
    let mut _64: T24_Stage;
    let mut _65: u32;
    let mut _66: u8;
    let mut _67: u32;
    let mut _68: usize;
    let mut _69: T71_Result;
    let mut _70: T69_Step;
    let mut _71: T29_Message;
    let mut _72: T12_Vec;
    let mut _73: usize;
    let mut _74: T45_Option;
    let mut _75: T43_Assembly;
    let mut _76: T47_MutSlice;
    let mut _77: *mut u8;
    let mut _78: usize;
    let mut _79: T36_Header;
    let mut _80: T12_Vec;
    let mut _81: T69_Step;
    let mut _82: *mut u8;
    let mut _84: usize;
    let mut _85: u32;
    let mut _86: ();
    let mut _88: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T36_Header>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T12_Vec>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _11 = _0.wrapping_add(rt::pick(8, 16));
            _10 = f133_deref(_11);
            _12 = _0.wrapping_add(rt::pick(20, 40)).cast::<usize>().read();
            _84 = _10.f1;
            _82 = _10.f0;
            _84 = rt::Int::sub(_84, _12);
            _84 = rt::Int::sub(_84, 1usize);
            _88 = _82.cast::<T44_Stream>().wrapping_add(_12).cast::<u8>();
            _2 = _88;
            _13 = _2.wrapping_add(4).cast::<T36_Header>().read();
            _3.cast::<T36_Header>().write(_13);
            _14 = _3.wrapping_add(8).cast::<u32>().read();
            _4 = _14 as usize;
            _5 = 0usize;
            _6 = _0.wrapping_add(rt::pick(24, 48)).cast::<usize>().read();
            'b0: {
                'b1: {
                    _15 = _2.wrapping_add(24);
                    _85 = <T45_Option as rt::Enum>::variant(_15, true);
                    match _85 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _16 = _15;
                    _19 = _3;
                    _20 = _16;
                    _18 = f202_continues(_19, _20);
                    _17 = !_18;
                    if _17 {
                        _23 = _2.cast::<u32>().read();
                        _22 = T30_ChunkError::v4(_23);
                        _21 = T71_Result::v1(_22);
                        return _21;
                    }
                    _25 = _16.wrapping_add(rt::pick(20, 24));
                    _24 = f57_len(_25);
                    _5 = _24;
                    _6 = rt::Int::sub(_6, _4);
                    break 'b0;
                }
            }
            _26 = rt::Int::sub(_4, _5);
            _27 = _0.cast::<usize>().read();
            _7 = f73_min(_26, _27);
            _28 = rt::Int::add(_5, _7);
            _8 = _28 == _4;
            'b2: {
                'b3: {
                    _29 = !_8;
                    if _29 {
                    } else {
                        break 'b3;
                    }
                    _31 = rt::Int::sub(67108864usize, _6);
                    _30 = _4 > _31;
                    if _30 {
                    } else {
                        break 'b3;
                    }
                    _33 = T30_ChunkError::v2();
                    _32 = T71_Result::v1(_33);
                    return _32;
                }
            }
            _37 = _0.wrapping_add(rt::pick(28, 56));
            _36 = f57_len(_37);
            _38 = _0.wrapping_add(rt::pick(40, 80)).cast::<usize>().read();
            _35 = rt::Int::sub(_36, _38);
            _34 = _35 < _7;
            if _34 {
                _40 = T69_Step::v0();
                _39 = T71_Result::v0(_40);
                return _39;
            }
            _41 = f54_new();
            _9.cast::<T12_Vec>().write(_41);
            'b4: {
                'b5: {
                    _44 = _0.wrapping_add(rt::pick(8, 16));
                    _43 = f67_deref_mut(_44);
                    _45 = _0.wrapping_add(rt::pick(20, 40)).cast::<usize>().read();
                    _84 = _43.f1;
                    _82 = _43.f0;
                    _84 = rt::Int::sub(_84, _45);
                    _84 = rt::Int::sub(_84, 1usize);
                    _88 = _82.cast::<T44_Stream>().wrapping_add(_45).cast::<u8>();
                    _46 = _88.wrapping_add(24);
                    _42 = f68_take(_46);
                    _85 = rt::Enum::variant_of(&_42);
                    match _85 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b5;
                        }
                    }
                    _47 = rt::field::<_, T43_Assembly>(&_42, 1, 0);
                    _48 = _47.f1;
                    _82 = _9;
                    _86 = f60_drop(_82);
                    _9.cast::<T12_Vec>().write(_48);
                    break 'b4;
                }
            }
            _49 = _9;
            _50 = f203_grow(_49, _7, _4);
            _56 = _0.wrapping_add(rt::pick(28, 56));
            _55 = f85_deref(_56);
            _58 = _0.wrapping_add(rt::pick(40, 80)).cast::<usize>().read();
            _61 = _0.wrapping_add(rt::pick(40, 80)).cast::<usize>().read();
            _59 = rt::Int::add(_61, _7);
            _57 = T66_Range { f0: _58, f1: _59 };
            _54 = f117_index(_57, _55);
            _84 = _54.f1;
            _82 = _54.f0;
            _53 = T0_RefSlice { f0: _82, f1: _84 };
            _52 = _9;
            _60 = f48_extend_from_slice(_52, _53);
            _62 = _0.wrapping_add(rt::pick(40, 80)).cast::<usize>().read();
            _63 = rt::Int::add(_62, _7);
            _0.wrapping_add(rt::pick(40, 80)).cast::<usize>().write(_63);
            _64 = T24_Stage::v0();
            _0.wrapping_add(rt::pick(4, 8)).cast::<T24_Stage>().write(_64);
            if _8 {
                _68 = _6;
                _0.wrapping_add(rt::pick(24, 48)).cast::<usize>().write(_68);
                _65 = _3.cast::<u32>().read();
                _66 = _3.wrapping_add(16).read();
                _67 = _3.wrapping_add(12).cast::<u32>().read();
                _72 = _9.cast::<T12_Vec>().read();
                _71 = T29_Message { f0: _65, f1: _66, f2: _67, f3: _72 };
                _70 = T69_Step::v2(_71);
                _69 = T71_Result::v0(_70);
                return _69;
            }
            _73 = rt::Int::add(_6, _4);
            _0.wrapping_add(rt::pick(24, 48)).cast::<usize>().write(_73);
            _79 = _3.cast::<T36_Header>().read();
            _80 = _9.cast::<T12_Vec>().read();
            _75 = T43_Assembly { f0: _79, f1: _80 };
            _74 = T45_Option::v1(_75);
            _77 = _0.wrapping_add(rt::pick(8, 16));
            _76 = f67_deref_mut(_77);
            _78 = _0.wrapping_add(rt::pick(20, 40)).cast::<usize>().read();
            _84 = _76.f1;
            _82 = _76.f0;
            _84 = rt::Int::sub(_84, _78);
            _84 = rt::Int::sub(_84, 1usize);
            _88 = _82.cast::<T44_Stream>().wrapping_add(_78).cast::<u8>();
            _82 = _88.wrapping_add(24);
            _86 = f204_drop(_82);
            _82.cast::<T45_Option>().write(_74);
            _81 = T69_Step::v1();
            _1 = T71_Result::v0(_81);
        }
    }
    return _1;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<kodecs_rtmp_wire::chunk::Stream, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl kodecs_rtmp_wire::chunk::Stream::impl-Drop>`
pub unsafe fn f130_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f205_drops_nothing();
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
                _12 = f206_slot(_5, _6);
                _14 = _12;
                _13 = f207_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<kodecs_rtmp_wire::chunk::Stream, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f131_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T44_Stream>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T44_Stream>();
    _8 = f196_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::len<kodecs_rtmp_wire::chunk::Stream, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f132_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<kodecs_rtmp_wire::chunk::Stream, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f133_deref(mut _0: *mut u8) -> T72_RefSlice {
    let mut _1: T72_RefSlice;
    let mut _2: T72_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T72_RefSlice;
    let mut _6: T72_RefSlice;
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
    _6 = f208_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T72_RefSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T72_RefSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T72_RefSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::from_raw_parts_mut<kodecs_rtmp_wire::chunk::Stream>`
#[inline]
pub unsafe fn f134_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T47_MutSlice {
    let mut _2: T47_MutSlice;
    let mut _3: T47_MutSlice;
    let mut _4: usize;
    let mut _5: T47_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T44_Stream; 0]>();
    _6 = _0;
    _5 = T47_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T47_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T47_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::mem::replace<core::option::Option<kodecs_rtmp_wire::chunk::Assembly>>`
#[inline]
pub unsafe fn f135_replace(mut _0: *mut u8, mut _1: T45_Option) -> T45_Option {
    let mut _2: T45_Option;
    let mut _3: *mut u8;
    let mut _4: T45_Option;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T45_Option>().read();
    _3.cast::<T45_Option>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `core::num::bits::impl-u32-2::swap_bytes`
#[inline]
pub unsafe fn f136_swap_bytes(mut _0: u32) -> u32 {
    let mut _1: u32;
    _1 = _0.swap_bytes();
    return _1;
}

/// `core::num::bits::impl-u32-3::to_le_bytes`
#[inline]
pub unsafe fn f137_to_le_bytes(mut _0: u32) -> [u8; 4] {
    let mut _1: [u8; 4];
    let mut _2: *mut u8;
    let mut _3: [u8; 4];
    let mut _4: bool;
    let mut _5: u16;
    let mut _6: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 4]>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = [0u8; 4];
        _2.cast::<[u8; 4]>().write(_3);
        _6 = _2;
        _5 = f209_store_u32(_6, _0);
        _4 = _5 == 1u16;
        if _4 {
            _1 = _2.cast::<[u8; 4]>().read();
        } else {
            _1 = f210_scatter(_0);
        }
    }
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u32::wrapping_sub`
#[inline]
pub unsafe fn f138_wrapping_sub(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32;
    _2 = _0.wrapping_sub(_1);
    return _2;
}

/// `core::cmp::impl-u32::min`
#[inline]
pub unsafe fn f139_min(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32;
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `kodecs_rtmp_wire::serializer::push_three`
pub unsafe fn f140_push_three(mut _0: u32, mut _1: *mut u8) -> () {
    let mut _2: u8;
    let mut _3: u8;
    let mut _4: u8;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: [u8; 4];
    let mut _16: *mut u8;
    let mut _17: T0_RefSlice;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: ();
    let mut _22: [u8; 3];
    let mut _25: usize;
    let mut _29: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 4]>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _14 = f69_to_be_bytes(_0);
        _5.cast::<[u8; 4]>().write(_14);
        _6 = 0usize;
        _7 = 1usize;
        _8 = 2usize;
        _9 = 3usize;
        _10 = 0usize;
        _11 = 1usize;
        _29 = _5.wrapping_add(_11);
        _2 = _29.read();
        _12 = 2usize;
        _29 = _5.wrapping_add(_12);
        _3 = _29.read();
        _13 = 3usize;
        _29 = _5.wrapping_add(_13);
        _4 = _29.read();
    }
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 3]>::uninit();
        _20 = (&raw mut storage).cast::<u8>();
        _22 = [_2, _3, _4];
        _20.cast::<[u8; 3]>().write(_22);
        _19 = _20;
        _18 = _19;
        _25 = 3usize;
        _17 = T0_RefSlice { f0: _18, f1: _25 };
        _16 = _1;
        _21 = f48_extend_from_slice(_16, _17);
    }
    return ();
}

/// `core::slice::element<u8>`
#[inline]
pub unsafe fn f141_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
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

/// `kodecs_rtmp_wire::cases::put`
pub unsafe fn f142_put(mut _0: *mut u8, mut _1: u32) -> () {
    let mut _3: *mut u8;
    let mut _4: T0_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: [u8; 4];
    let mut _12: usize;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 4]>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = f137_to_le_bytes(_1);
        _7.cast::<[u8; 4]>().write(_9);
        _6 = _7;
        _5 = _6;
        _12 = 4usize;
        _4 = T0_RefSlice { f0: _5, f1: _12 };
        _3 = _0;
        _8 = f48_extend_from_slice(_3, _4);
    }
    return ();
}

/// `kodecs_rtmp_wire::cases::put_value`
pub unsafe fn f143_put_value(mut _0: T6_Value, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _4: *mut u8;
    let mut _5: u8;
    let mut _6: ();
    let mut _7: u64;
    let mut _9: *mut u8;
    let mut _10: T0_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _15: [u8; 8];
    let mut _16: T7_RefStr;
    let mut _18: *mut u8;
    let mut _19: T0_RefSlice;
    let mut _20: T0_RefSlice;
    let mut _21: ();
    let mut _22: T8_Properties;
    let mut _23: bool;
    let mut _24: T8_Properties;
    let mut _25: usize;
    let mut _26: *mut u8;
    let mut _27: ();
    let mut _28: T2_Values;
    let mut _29: bool;
    let mut _30: T2_Values;
    let mut _31: usize;
    let mut _32: *mut u8;
    let mut _33: ();
    let mut _34: *mut u8;
    let mut _36: usize;
    let mut _37: u32;
    _5 = f211_tag(_0);
    _4 = _2;
    _6 = f46_push(_4, _5);
    _37 = rt::Enum::variant_of(&_0);
    match _37 as u32 {
        0 => {
            _7 = rt::field::<_, u64>(&_0, 0, 8);
            {
                let mut storage = core::mem::MaybeUninit::<[u8; 8]>::uninit();
                _13 = (&raw mut storage).cast::<u8>();
                _15 = f99_to_le_bytes(_7);
                _13.cast::<[u8; 8]>().write(_15);
                _12 = _13;
                _11 = _12;
                _36 = 8usize;
                _10 = T0_RefSlice { f0: _11, f1: _36 };
                _9 = _2;
                _14 = f48_extend_from_slice(_9, _10);
            }
        }
        2 => {
            _16 = rt::field::<_, T7_RefStr>(&_0, 2, rt::pick(4, 8));
            _20 = f44_as_bytes(_16);
            _36 = _20.f1;
            _34 = _20.f0;
            _19 = T0_RefSlice { f0: _34, f1: _36 };
            _18 = _2;
            _21 = f81_put_bytes(_18, _19);
        }
        3 => {
            _22 = rt::field::<_, T8_Properties>(&_0, 3, rt::pick(4, 8));
            _23 = _1 < 64usize;
            if _23 {
                _24 = _22;
                _25 = rt::Int::add(_1, 1usize);
                _26 = _2;
                _27 = f212_put_properties(_24, _25, _26);
            }
        }
        4 => {
            _28 = rt::field::<_, T2_Values>(&_0, 4, rt::pick(4, 8));
            _29 = _1 < 64usize;
            if _29 {
                _30 = _28;
                _31 = rt::Int::add(_1, 1usize);
                _32 = _2;
                _33 = f75_put_values(_30, _31, _32);
            }
        }
        1 | 5 | 6 => {
        }
        _ => {
            rt::unreachable();
        }
    }
    return ();
}

/// `kodecs_rtmp_wire::amf0::Amf0Error::impl-Drop::drop`
#[inline]
pub unsafe fn f144_drop(mut _0: *mut u8) -> () {
    let mut _4: u32;
    _4 = <T3_Amf0Error as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            return ();
        }
        2 => {
            return ();
        }
        3 => {
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::num::unsigned::arithmetic::impl-u32::wrapping_mul`
#[inline]
pub unsafe fn f145_wrapping_mul(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32;
    _2 = _0.wrapping_mul(_1);
    return _2;
}

/// `kodecs_rtmp_wire::cases::follow`
pub unsafe fn f146_follow(mut _0: *mut u8, mut _1: u8, mut _2: T0_RefSlice, mut _3: *mut u8) -> () {
    let mut _4: u8;
    let mut _5: u8;
    let mut _6: u8;
    let mut _7: u8;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: u32;
    let mut _15: [u8; 4];
    let mut _16: bool;
    let mut _18: *mut u8;
    let mut _19: u8;
    let mut _20: bool;
    let mut _21: ();
    let mut _23: *mut u8;
    let mut _24: usize;
    let mut _25: bool;
    let mut _26: *mut u8;
    let mut _27: ();
    let mut _28: *mut u8;
    let mut _30: usize;
    let mut _34: *mut u8;
    'b0: {
        'b1: {
            _13 = _2.f1;
            _8 = _13 == 4usize;
            if _8 {
            } else {
                break 'b1;
            }
            _9 = 0usize;
            _30 = _2.f1;
            _28 = _2.f0;
            _30 = rt::Int::sub(_30, _9);
            _30 = rt::Int::sub(_30, 1usize);
            _34 = _28.wrapping_add(_9);
            _4 = _34.read();
            _10 = 1usize;
            _30 = _2.f1;
            _28 = _2.f0;
            _30 = rt::Int::sub(_30, _10);
            _30 = rt::Int::sub(_30, 1usize);
            _34 = _28.wrapping_add(_10);
            _5 = _34.read();
            _11 = 2usize;
            _30 = _2.f1;
            _28 = _2.f0;
            _30 = rt::Int::sub(_30, _11);
            _30 = rt::Int::sub(_30, 1usize);
            _34 = _28.wrapping_add(_11);
            _6 = _34.read();
            _12 = 3usize;
            _30 = _2.f1;
            _28 = _2.f0;
            _30 = rt::Int::sub(_30, _12);
            _30 = rt::Int::sub(_30, 1usize);
            _34 = _28.wrapping_add(_12);
            _7 = _34.read();
            _15 = [_4, _5, _6, _7];
            _14 = f213_from_be_bytes(_15);
            _16 = _1 == 1u8;
            if _16 {
                _24 = _14 as usize;
                _23 = _0;
                _20 = f14_set_max_chunk(_23, _24);
                if _20 {
                    _19 = 1u8;
                } else {
                    _19 = 0u8;
                }
                _18 = _3;
                _21 = f46_push(_18, _19);
            } else {
                _25 = _1 == 2u8;
                if _25 {
                    _26 = _0;
                    _27 = f16_abort(_26, _14);
                }
            }
            break 'b0;
        }
    }
    return ();
}

/// `core::result::Result::impl-Drop::drop<core::option::Option<kodecs_rtmp_wire::chunk::Message>, kodecs_rtmp_wire::chunk::ChunkError, impl core::option::Option::impl-Drop<kodecs_rtmp_wire::chunk::Message, impl kodecs_rtmp_wire::chunk::Message::impl-Drop>, impl kodecs_rtmp_wire::chunk::ChunkError::impl-Drop>`
#[inline]
pub unsafe fn f147_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T27_Result as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            _1 = _0.wrapping_add(rt::pick(4, 8));
            _5 = f214_drop(_1);
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(4);
            _5 = f215_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `kodecs_rtmp_wire::cases::put_chunk_error`
pub unsafe fn f148_put_chunk_error(mut _0: T30_ChunkError, mut _1: *mut u8) -> () {
    let mut _2: u32;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: ();
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: u32;
    let mut _14: *mut u8;
    let mut _15: ();
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: *mut u8;
    let mut _19: ();
    let mut _23: u32;
    _23 = rt::Enum::variant_of(&_0);
    match _23 as u32 {
        0 => {
            _2 = rt::field::<_, u32>(&_0, 0, 4);
            _3 = _1;
            _4 = f46_push(_3, 200u8);
            _5 = _1;
            _6 = f142_put(_5, _2);
        }
        1 => {
            _7 = _1;
            _8 = f46_push(_7, 201u8);
        }
        2 => {
            _9 = _1;
            _10 = f46_push(_9, 202u8);
        }
        3 => {
            _11 = _1;
            _12 = f46_push(_11, 203u8);
        }
        4 => {
            _13 = rt::field::<_, u32>(&_0, 4, 4);
            _14 = _1;
            _15 = f46_push(_14, 204u8);
            _16 = _1;
            _17 = f142_put(_16, _13);
        }
        5 => {
            _18 = _1;
            _19 = f46_push(_18, 205u8);
        }
        _ => {
            rt::unreachable();
        }
    }
    return ();
}

/// `kodecs_rtmp_wire::cases::decode_chunks::promoted-0`
pub static S3_promoted_0: rt::Static<[u8; 0]> = rt::Static::new(unsafe { [] });

/// `kodecs_rtmp_wire::cases::decode_chunks::promoted-1`
pub static S4_promoted_1: rt::Static<[u8; 0]> = rt::Static::new(unsafe { [] });

/// `core::slice::from_raw_parts<u8>`
#[inline]
pub unsafe fn f149_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T0_RefSlice {
    let mut _2: T0_RefSlice;
    let mut _3: T0_RefSlice;
    let mut _4: T0_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T0_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T0_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T0_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::iter::impl-IntoIterator-for-a-T::into_iter<u8>`
pub unsafe fn f150_into_iter(mut _0: T0_RefSlice) -> T73_Iter {
    let mut _1: T73_Iter;
    _1 = f216_iter(_0);
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<u8>`
pub unsafe fn f151_next(mut _0: *mut u8) -> T74_Option {
    let mut _1: T74_Option;
    let mut _2: T0_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T74_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T0_RefSlice>().read();
    _3 = _0.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T74_Option::v0();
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
    _1 = T74_Option::v1(_8);
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_mul`
#[inline]
pub unsafe fn f152_wrapping_mul(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.wrapping_mul(_1);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<u8>`
#[inline]
pub unsafe fn f153_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `kodecs_rtmp_wire::amf0::impl-Reader-a::ends`
pub unsafe fn f154_ends(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: bool;
    let mut _9: T0_RefSlice;
    let mut _10: T0_RefSlice;
    let mut _11: T0_RefSlice;
    let mut _12: usize;
    let mut _13: u8;
    let mut _14: u8;
    let mut _15: u8;
    let mut _16: T0_RefSlice;
    let mut _17: *mut u8;
    let mut _19: usize;
    let mut _23: *mut u8;
    'b0: {
        'b1: {
            _12 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _2 = _12 >= 3usize;
            if _2 {
            } else {
                break 'b1;
            }
            _3 = 0usize;
            _19 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _17 = rt::non_null(_0.cast::<*mut u8>().read());
            _19 = rt::Int::sub(_19, _3);
            _19 = rt::Int::sub(_19, 1usize);
            _23 = _17.wrapping_add(_3);
            _13 = _23.read();
            _4 = _13 == 0u8;
            if _4 {
            } else {
                break 'b1;
            }
            _5 = 1usize;
            _19 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _17 = rt::non_null(_0.cast::<*mut u8>().read());
            _19 = rt::Int::sub(_19, _5);
            _19 = rt::Int::sub(_19, 1usize);
            _23 = _17.wrapping_add(_5);
            _14 = _23.read();
            _6 = _14 == 0u8;
            if _6 {
            } else {
                break 'b1;
            }
            _7 = 2usize;
            _19 = _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _17 = rt::non_null(_0.cast::<*mut u8>().read());
            _19 = rt::Int::sub(_19, _7);
            _19 = rt::Int::sub(_19, 1usize);
            _23 = _17.wrapping_add(_7);
            _15 = _23.read();
            _8 = _15 == 9u8;
            if _8 {
            } else {
                break 'b1;
            }
            _10 = _0.cast::<T0_RefSlice>().read();
            _11 = f56_middle(_10, 3usize, 0usize);
            _9 = _11;
            _19 = _9.f1;
            _17 = _9.f0;
            _16 = T0_RefSlice { f0: _17, f1: _19 };
            _0.cast::<T0_RefSlice>().write(_16);
            _1 = true;
            break 'b0;
        }
        'b2: {
            _1 = false;
            break 'b0;
        }
    }
    return _1;
}

/// `core::str::utf8::automaton::skip_valid`
pub unsafe fn f155_skip_valid(mut _0: T0_RefSlice) -> usize {
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: u64;
    let mut _6: T85_generated_5515cc7a453fbe40;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: T86_generated_5515cc7a453fbe40;
    let mut _10: usize;
    let mut _11: T0_RefSlice;
    let mut _12: bool;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: u64;
    let mut _16: bool;
    let mut _17: bool;
    let mut _18: bool;
    let mut _19: usize;
    let mut _20: T0_RefSlice;
    let mut _21: usize;
    let mut _22: usize;
    let mut _23: u64;
    let mut _24: bool;
    let mut _25: bool;
    let mut _26: bool;
    let mut _27: usize;
    let mut _28: u64;
    let mut _29: T0_RefSlice;
    let mut _30: usize;
    let mut _31: bool;
    let mut _32: usize;
    let mut _33: usize;
    let mut _34: T86_generated_5515cc7a453fbe40;
    let mut _35: bool;
    let mut _36: u64;
    let mut _37: usize;
    let mut _38: usize;
    let mut _39: u64;
    let mut _40: u64;
    let mut _41: u8;
    let mut _42: bool;
    let mut _43: u64;
    let mut _44: u64;
    let mut _45: u64;
    let mut _46: bool;
    let mut _47: u64;
    let mut _48: T0_RefSlice;
    let mut _49: *mut u8;
    let mut _51: usize;
    let mut _55: *mut u8;
    _7 = f52_len(_0);
    _8 = f217_ROWS();
    _6 = T85_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    _2 = _6.f0;
    _3 = _6.f1;
    _51 = _0.f1;
    _49 = _0.f0;
    _11 = T0_RefSlice { f0: _49, f1: _51 };
    _10 = f218_ascii_start(_11);
    _9 = T86_generated_5515cc7a453fbe40 { f0: _10, f1: 6u64 };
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
                                _20 = T0_RefSlice { f0: _49, f1: _51 };
                                _22 = _4;
                                _21 = rt::Int::add(_22, 16usize);
                                _17 = f219_is_ascii_block(_20, _21);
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
                        _29 = T0_RefSlice { f0: _49, f1: _51 };
                        _26 = f220_is_ascii_tail(_29, _4);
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
                _34 = T86_generated_5515cc7a453fbe40 { f0: _4, f1: _5 };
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
        _48 = T0_RefSlice { f0: _49, f1: _51 };
        _1 = f221_last_start(_48, _4);
    }
    return _1;
}

/// `core::str::scanning::skip_ascii`
pub unsafe fn f156_skip_ascii(mut _0: T0_RefSlice, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T87_generated_5515cc7a453fbe40;
    let mut _7: usize;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: T0_RefSlice;
    let mut _12: usize;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: usize;
    let mut _16: u8;
    let mut _17: *mut u8;
    let mut _19: usize;
    let mut _23: *mut u8;
    _7 = f52_len(_0);
    _6 = T87_generated_5515cc7a453fbe40 { f0: _7, f1: _1 };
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
                    _11 = T0_RefSlice { f0: _17, f1: _19 };
                    _12 = rt::Int::add(_4, 8usize);
                    _9 = f222_is_ascii_word(_11, _12);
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

/// `core::str::utf8::decode`
pub unsafe fn f157_decode(mut _0: T0_RefSlice) -> T75_Result {
    let mut _1: T75_Result;
    let mut _2: u32;
    let mut _3: u32;
    let mut _4: T75_Result;
    let mut _5: u32;
    let mut _6: T0_RefSlice;
    let mut _7: u32;
    let mut _8: T0_RefSlice;
    let mut _9: u32;
    let mut _10: T0_RefSlice;
    let mut _11: u32;
    let mut _12: T0_RefSlice;
    let mut _13: u32;
    let mut _14: usize;
    let mut _15: T75_Result;
    let mut _16: T88_Option;
    let mut _17: T75_Result;
    let mut _18: *mut u8;
    let mut _20: usize;
    let mut _21: u32;
    _20 = _0.f1;
    _18 = _0.f0;
    _6 = T0_RefSlice { f0: _18, f1: _20 };
    _5 = f223_byte_at(_6, 0usize);
    _20 = _0.f1;
    _18 = _0.f0;
    _8 = T0_RefSlice { f0: _18, f1: _20 };
    _7 = f223_byte_at(_8, 1usize);
    _20 = _0.f1;
    _18 = _0.f0;
    _10 = T0_RefSlice { f0: _18, f1: _20 };
    _9 = f223_byte_at(_10, 2usize);
    _20 = _0.f1;
    _18 = _0.f0;
    _12 = T0_RefSlice { f0: _18, f1: _20 };
    _11 = f223_byte_at(_12, 3usize);
    _4 = f224_combine(_5, _7, _9, _11);
    _21 = rt::Enum::variant_of(&_4);
    match _21 as u32 {
        0 => {
            _13 = rt::field::<_, u32>(&_4, 0, 4);
            _2 = _13;
        }
        1 => {
            _14 = rt::field::<_, usize>(&_4, 1, rt::pick(4, 8));
            _15 = T75_Result::v1(_14);
            return _15;
        }
        _ => {
            rt::unreachable();
        }
    }
    'b0: {
        'b1: {
            _16 = f225_from_u32(_2);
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
        _17 = T75_Result::v1(0usize);
        return _17;
    }
    _1 = T75_Result::v0(_3);
    return _1;
}

/// `core::char::impl-char::len_utf8`
#[inline]
pub unsafe fn f158_len_utf8(mut _0: u32) -> usize {
    let mut _1: usize;
    let mut _2: u32;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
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
#[inline]
pub unsafe fn f159_new(mut _0: usize, mut _1: usize, mut _2: usize) -> T58_Utf8Error {
    let mut _3: T58_Utf8Error;
    let mut _4: T46_Option;
    let mut _5: bool;
    let mut _6: bool;
    _5 = _1 == 0usize;
    if _5 {
        _4 = T46_Option::v1(1usize);
    } else {
        _6 = _1 < _2;
        if _6 {
            _4 = T46_Option::v1(_1);
        } else {
            _4 = T46_Option::v0();
        }
    }
    _3 = T58_Utf8Error { f0: _0, f1: _4 };
    return _3;
}

/// `core::cmp::scalars::impl-PartialEq-for-u8::eq_in_bulk`
#[inline(always)]
pub unsafe fn f160_eq_in_bulk(mut _0: T0_RefSlice, mut _1: T0_RefSlice) -> T76_Result {
    let mut _2: T76_Result;
    let mut _3: bool;
    let mut _4: T0_RefSlice;
    let mut _5: T0_RefSlice;
    let mut _6: T76_Result;
    let mut _7: T0_RefSlice;
    let mut _8: T0_RefSlice;
    let mut _9: bool;
    let mut _10: T0_RefSlice;
    let mut _11: T0_RefSlice;
    let mut _12: *mut u8;
    let mut _14: usize;
    _14 = _0.f1;
    _12 = _0.f0;
    _4 = T0_RefSlice { f0: _12, f1: _14 };
    _14 = _1.f1;
    _12 = _1.f0;
    _5 = T0_RefSlice { f0: _12, f1: _14 };
    _3 = f226_are_long(_4, _5);
    if _3 {
        _14 = _0.f1;
        _12 = _0.f0;
        _7 = T0_RefSlice { f0: _12, f1: _14 };
        _14 = _1.f1;
        _12 = _1.f0;
        _8 = T0_RefSlice { f0: _12, f1: _14 };
        _6 = f227_eq_by_blocks(_7, _8);
        return _6;
    }
    _14 = _0.f1;
    _12 = _0.f0;
    _10 = T0_RefSlice { f0: _12, f1: _14 };
    _14 = _1.f1;
    _12 = _1.f0;
    _11 = T0_RefSlice { f0: _12, f1: _14 };
    _9 = f228_are_equal(_10, _11);
    _2 = T76_Result::v0(_9);
    return _2;
}

/// `core::cmp::scalars::impl-PartialEq-for-u8::eq`
#[inline]
pub unsafe fn f161_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: u8;
    let mut _4: u8;
    _3 = _0.read();
    _4 = _1.read();
    _2 = _3 == _4;
    return _2;
}

/// `alloc::vec::buffer::least_capacity`
#[inline]
pub unsafe fn f162_least_capacity(mut _0: usize) -> usize {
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
pub unsafe fn f163_max(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `alloc::vec::buffer::resize_or_abort<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline(never)]
pub unsafe fn f164_resize_or_abort(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> *mut u8 {
    let mut _6: *mut u8;
    let mut _7: T89_Result;
    let mut _8: *mut u8;
    let mut _9: T68_generated_7f443bcd057b90f4;
    let mut _13: u32;
    _7 = f229_resize(_0, _1, _2, _3, _4, _5);
    _13 = rt::Enum::variant_of(&_7);
    match _13 as u32 {
        0 => {
            _8 = rt::field::<_, *mut u8>(&_7, 0, rt::pick(4, 8));
            _6 = _8;
        }
        1 => {
            _9 = f192_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _6;
}

/// `core::slice::loading::store_u64`
#[inline(always)]
pub unsafe fn f165_store_u64(mut _0: *mut u8, mut _1: u64) -> u16 {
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
pub unsafe fn f166_scatter(mut _0: u64) -> [u8; 8] {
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

/// `core::slice::views::empty_mut<core::slot::Slot<u8>>`
#[inline]
pub unsafe fn f167_empty_mut() -> T77_MutSlice {
    let mut _0: T77_MutSlice;
    let mut _1: T77_MutSlice;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T77_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T90_Slot; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T77_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T77_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T77_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::slice::views::empty<u8>`
#[inline]
pub unsafe fn f168_empty() -> T0_RefSlice {
    let mut _0: T0_RefSlice;
    let mut _1: T0_RefSlice;
    let mut _2: T91_MutSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _2 = f230_empty_mut();
    _5 = _2.f1;
    _3 = _2.f0;
    _1 = T0_RefSlice { f0: _3, f1: _5 };
    _5 = _1.f1;
    _3 = _1.f0;
    _0 = T0_RefSlice { f0: _3, f1: _5 };
    return _0;
}

/// `core::clone::impl-Clone-for-T::clone_in_bulk<u8>`
#[inline]
pub unsafe fn f169_clone_in_bulk(mut _0: T77_MutSlice, mut _1: T0_RefSlice) -> bool {
    let mut _2: bool;
    let mut _4: T77_MutSlice;
    let mut _5: T0_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T0_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T77_MutSlice { f0: _6, f1: _8 };
    _2 = f231_copy_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::gap::apply<alloc::vec::Vec<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>, core::slice::RefSlice<u8>>, impl alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>>`
#[inline]
pub unsafe fn f170_apply(mut _0: T59_closure_1, mut _1: T12_Vec) -> T12_Vec {
    let mut _2: T12_Vec;
    let mut _3: T59_closure_1;
    let mut _4: T92_generated_f8fa5e1c5000811a;
    _3 = _0;
    _4 = T92_generated_f8fa5e1c5000811a { f0: _1 };
    _2 = f232_call_once(_3, _4);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::clone_into_spare<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f171_clone_into_spare(mut _0: *mut u8, mut _1: T0_RefSlice, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: ();
    let mut _10: bool;
    let mut _11: u8;
    let mut _12: T0_RefSlice;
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
    _9 = f233_make_room(_3, _8, _2);
    _5 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _6 = rt::non_null(_3.cast::<*mut u8>().read());
    _7 = 0usize;
    'b0: {
        'l1: loop {
            _10 = _7 != _2;
            if _10 {
                _20 = _1.f1;
                _18 = _1.f0;
                _12 = T0_RefSlice { f0: _18, f1: _20 };
                _11 = f234_clone_at(_12, _7);
                _14 = _6;
                _15 = rt::Int::add(_5, _7);
                _13 = f97_slot(_14, _15);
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

/// `core::num::overflow::impl-Overflow-for-usize::overflow`
#[inline]
pub unsafe fn f172_overflow(mut _0: usize) -> T61_TryFromIntError {
    let mut _1: T61_TryFromIntError;
    let mut _2: T62_IntErrorKind;
    _2 = T62_IntErrorKind::v2();
    _1 = T61_TryFromIntError { f0: _2 };
    return _1;
}

/// `core::num::bits::impl-u16-2::swap_bytes`
#[inline]
pub unsafe fn f173_swap_bytes(mut _0: u16) -> u16 {
    let mut _1: u16;
    _1 = _0.swap_bytes();
    return _1;
}

/// `core::num::bits::impl-u16-3::to_le_bytes`
#[inline]
pub unsafe fn f174_to_le_bytes(mut _0: u16) -> [u8; 2] {
    let mut _1: [u8; 2];
    let mut _2: *mut u8;
    let mut _3: [u8; 2];
    let mut _4: bool;
    let mut _5: u16;
    let mut _6: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 2]>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = [0u8; 2];
        _2.cast::<[u8; 2]>().write(_3);
        _6 = _2;
        _5 = f235_store_u16(_6, _0);
        _4 = _5 == 1u16;
        if _4 {
            _1 = _2.cast::<[u8; 2]>().read();
        } else {
            _1 = f236_scatter(_0);
        }
    }
    return _1;
}

/// `core::ops::impl-Drop-for-T::drop<u32>`
#[inline]
pub unsafe fn f175_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::result::Result::impl-Drop::drop<u32, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u32>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
#[inline]
pub unsafe fn f176_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T63_Result as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            _1 = _0.wrapping_add(4);
            _5 = f175_drop(_1);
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

/// `alloc::alloc::checked_size<u8>`
pub unsafe fn f177_checked_size(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T68_generated_7f443bcd057b90f4;
    let mut _5: usize;
    _3 = f238_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f192_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<u8>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `alloc::alloc::allocate_bytes`
#[inline]
pub unsafe fn f178_allocate_bytes(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T89_Result;
    let mut _6: *mut u8;
    let mut _7: T68_generated_7f443bcd057b90f4;
    let mut _11: u32;
    _4 = S9_LEDGER.get();
    _3 = _4;
    _5 = f239_take(_0, _1);
    _11 = rt::Enum::variant_of(&_5);
    match _11 as u32 {
        0 => {
            _6 = rt::field::<_, *mut u8>(&_5, 0, rt::pick(4, 8));
            _2 = _6;
        }
        1 => {
            _7 = f192_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `kodecs_rtmp_wire::handshake::SERVER_KEY::constant-value`
pub static S5_constant_value: rt::Static<[u8; 68]> = rt::Static::new(unsafe { [71u8, 101u8, 110u8, 117u8, 105u8, 110u8, 101u8, 32u8, 65u8, 100u8, 111u8, 98u8, 101u8, 32u8, 70u8, 108u8, 97u8, 115u8, 104u8, 32u8, 77u8, 101u8, 100u8, 105u8, 97u8, 32u8, 83u8, 101u8, 114u8, 118u8, 101u8, 114u8, 32u8, 48u8, 48u8, 49u8, 240u8, 238u8, 194u8, 74u8, 128u8, 104u8, 190u8, 232u8, 46u8, 0u8, 208u8, 209u8, 2u8, 158u8, 126u8, 87u8, 110u8, 236u8, 93u8, 45u8, 41u8, 128u8, 111u8, 171u8, 147u8, 184u8, 230u8, 54u8, 207u8, 235u8, 49u8, 174u8] });

/// `kodecs_rtmp_wire::handshake::CLIENT_KEY::constant-value`
pub static S6_constant_value: rt::Static<[u8; 62]> = rt::Static::new(unsafe { [71u8, 101u8, 110u8, 117u8, 105u8, 110u8, 101u8, 32u8, 65u8, 100u8, 111u8, 98u8, 101u8, 32u8, 70u8, 108u8, 97u8, 115u8, 104u8, 32u8, 80u8, 108u8, 97u8, 121u8, 101u8, 114u8, 32u8, 48u8, 48u8, 49u8, 240u8, 238u8, 194u8, 74u8, 128u8, 104u8, 190u8, 232u8, 46u8, 0u8, 208u8, 209u8, 2u8, 158u8, 126u8, 87u8, 110u8, 236u8, 93u8, 45u8, 41u8, 128u8, 111u8, 171u8, 147u8, 184u8, 230u8, 54u8, 207u8, 235u8, 49u8, 174u8] });

/// `kodecs_rtmp_wire::handshake::digest_at`
pub unsafe fn f179_digest_at(mut _0: T17_Side, mut _1: T0_RefSlice, mut _2: usize) -> T67_Option {
    let mut _3: T67_Option;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: T17_Side;
    let mut _7: T0_RefSlice;
    let mut _8: T0_RefSlice;
    let mut _9: T0_RefSlice;
    let mut _10: T64_RangeTo;
    let mut _11: T0_RefSlice;
    let mut _12: T0_RefSlice;
    let mut _13: T0_RefSlice;
    let mut _14: T65_RangeFrom;
    let mut _15: usize;
    let mut _16: [u8; 32];
    let mut _17: bool;
    let mut _18: usize;
    let mut _19: bool;
    let mut _20: u8;
    let mut _21: usize;
    let mut _22: usize;
    let mut _23: u8;
    let mut _24: T67_Option;
    let mut _25: [u8; 32];
    let mut _26: *mut u8;
    let mut _28: usize;
    let mut _32: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 32]>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _6 = _0;
        _28 = _1.f1;
        _26 = _1.f0;
        _9 = T0_RefSlice { f0: _26, f1: _28 };
        _10 = T64_RangeTo { f0: _2 };
        _8 = f112_index(_10, _9);
        _28 = _8.f1;
        _26 = _8.f0;
        _7 = T0_RefSlice { f0: _26, f1: _28 };
        _28 = _1.f1;
        _26 = _1.f0;
        _13 = T0_RefSlice { f0: _26, f1: _28 };
        _15 = rt::Int::add(_2, 32usize);
        _14 = T65_RangeFrom { f0: _15 };
        _12 = f113_index(_14, _13);
        _28 = _12.f1;
        _26 = _12.f0;
        _11 = T0_RefSlice { f0: _26, f1: _28 };
        _16 = f114_sign(_6, _7, _11);
        _4.cast::<[u8; 32]>().write(_16);
        _5 = 0usize;
        'b0: {
            'l1: loop {
                _18 = _5;
                _17 = _18 < 32usize;
                if _17 {
                    _21 = rt::Int::add(_2, _5);
                    _28 = _1.f1;
                    _26 = _1.f0;
                    _28 = rt::Int::sub(_28, _21);
                    _28 = rt::Int::sub(_28, 1usize);
                    _32 = _26.wrapping_add(_21);
                    _20 = _32.read();
                    _22 = _5;
                    _32 = _4.wrapping_add(_22);
                    _23 = _32.read();
                    _19 = _20 != _23;
                    if _19 {
                        _24 = T67_Option::v0();
                        return _24;
                    }
                    _5 = rt::Int::add(_5, 1usize);
                } else {
                    break 'b0;
                }
            }
        }
        _25 = _4.cast::<[u8; 32]>().read();
        _3 = T67_Option::v1(_25);
    }
    return _3;
}

/// `core::slice::index::between<u8>`
#[inline]
pub unsafe fn f180_between(mut _0: T0_RefSlice, mut _1: usize, mut _2: usize) -> T0_RefSlice {
    let mut _3: T0_RefSlice;
    let mut _4: T0_RefSlice;
    let mut _5: *mut u8;
    let mut _6: T0_RefSlice;
    let mut _7: T49_generated_5515cc7a453fbe40;
    let mut _8: T49_generated_5515cc7a453fbe40;
    let mut _9: *mut u8;
    let mut _11: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T49_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _7 = f74_split_at(_0, _2);
        _6 = _7.f0;
        _8 = f74_split_at(_6, _1);
        _5.cast::<T49_generated_5515cc7a453fbe40>().write(_8);
        _11 = _5.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
        _9 = rt::non_null(_5.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
        _4 = T0_RefSlice { f0: _9, f1: _11 };
    }
    _11 = _4.f1;
    _9 = _4.f0;
    _3 = T0_RefSlice { f0: _9, f1: _11 };
    return _3;
}

/// `kodecs_rtmp_wire::handshake::sign_answer::promoted-0`
pub static S7_promoted_0: rt::Static<[u8; 0]> = rt::Static::new(unsafe { [] });

/// `kodecs_rtmp_wire::handshake::sign_answer::promoted-1`
pub static S8_promoted_1: rt::Static<[u8; 0]> = rt::Static::new(unsafe { [] });

/// `kodecs_rtmp_wire::sha256::hash`
pub unsafe fn f181_hash(mut _0: T0_RefSlice) -> [u8; 32] {
    let mut _1: [u8; 32];
    let mut _2: *mut u8;
    let mut _3: T78_Sha256;
    let mut _5: *mut u8;
    let mut _6: T0_RefSlice;
    let mut _7: ();
    let mut _8: T78_Sha256;
    let mut _9: *mut u8;
    let mut _11: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T78_Sha256>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f183_new();
        _2.cast::<T78_Sha256>().write(_3);
        _11 = _0.f1;
        _9 = _0.f0;
        _6 = T0_RefSlice { f0: _9, f1: _11 };
        _5 = _2;
        _7 = f185_update(_5, _6);
        _8 = _2.cast::<T78_Sha256>().read();
        _1 = f186_finish(_8);
    }
    return _1;
}

/// `core::array::impl-T-N::as_slice<u8, 32>`
#[inline]
pub unsafe fn f182_as_slice(mut _0: *mut u8) -> T0_RefSlice {
    let mut _1: T0_RefSlice;
    let mut _2: T0_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _6: usize;
    _3 = _0;
    _6 = 32usize;
    _2 = T0_RefSlice { f0: _3, f1: _6 };
    _6 = _2.f1;
    _4 = _2.f0;
    _1 = T0_RefSlice { f0: _4, f1: _6 };
    return _1;
}

/// `kodecs_rtmp_wire::sha256::impl-Sha256::new`
pub unsafe fn f183_new() -> T78_Sha256 {
    let mut _0: T78_Sha256;
    let mut _1: [u32; 8];
    let mut _2: [u8; 64];
    _1 = [1779033703u32, 3144134277u32, 1013904242u32, 2773480762u32, 1359893119u32, 2600822924u32, 528734635u32, 1541459225u32];
    _2 = [0u8; 64];
    _0 = T78_Sha256 { f0: _1, f1: _2, f2: 0usize, f3: 0u64 };
    return _0;
}

/// `kodecs_rtmp_wire::sha256::impl-Sha256::push`
pub unsafe fn f184_push(mut _0: *mut u8, mut _1: u8) -> () {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: [u32; 8];
    let mut _7: [u32; 8];
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _16: *mut u8;
    _2 = _0.wrapping_add(96).cast::<usize>().read();
    _3 = _2;
    _16 = _0.wrapping_add(_3);
    _16.write(_1);
    _5 = rt::Int::add(_2, 1usize);
    _4 = _5 == 64usize;
    if _4 {
        _7 = _0.wrapping_add(64).cast::<[u32; 8]>().read();
        _8 = _0;
        _6 = f240_compress(_7, _8);
        _0.wrapping_add(64).cast::<[u32; 8]>().write(_6);
        _0.wrapping_add(96).cast::<usize>().write(0usize);
    } else {
        _9 = rt::Int::add(_2, 1usize);
        _0.wrapping_add(96).cast::<usize>().write(_9);
    }
    return ();
}

/// `kodecs_rtmp_wire::sha256::impl-Sha256::update`
pub unsafe fn f185_update(mut _0: *mut u8, mut _1: T0_RefSlice) -> () {
    let mut _2: T73_Iter;
    let mut _3: *mut u8;
    let mut _4: T74_Option;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: *mut u8;
    let mut _9: u8;
    let mut _10: ();
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _18: u32;
    let mut _19: ();
    _2 = f150_into_iter(_1);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T73_Iter>::uninit();
                _3 = (&raw mut storage).cast::<u8>();
                _3.cast::<T73_Iter>().write(_2);
                'b2: {
                    'l3: loop {
                        _5 = _3;
                        _4 = f151_next(_5);
                        _18 = rt::Enum::variant_of(&_4);
                        match _18 as u32 {
                            1 => {
                                _6 = rt::field::<_, *mut u8>(&_4, 1, 0);
                                _9 = _6.read();
                                _8 = _0;
                                _10 = f184_push(_8, _9);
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
                _15 = _3;
                _19 = f153_drop(_15);
            }
            break 'b0;
        }
    }
    _12 = _0.wrapping_add(104).cast::<u64>().read();
    _14 = f52_len(_1);
    _13 = _14 as u64;
    _11 = f241_wrapping_add(_12, _13);
    _0.wrapping_add(104).cast::<u64>().write(_11);
    return ();
}

/// `kodecs_rtmp_wire::sha256::impl-Sha256::finish`
pub unsafe fn f186_finish(mut _0: T78_Sha256) -> [u8; 32] {
    let mut _1: [u8; 32];
    let mut _2: *mut u8;
    let mut _3: u64;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: u64;
    let mut _8: *mut u8;
    let mut _9: ();
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: bool;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: *mut u8;
    let mut _21: ();
    let mut _22: T73_Iter;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: [u8; 8];
    let mut _26: *mut u8;
    let mut _27: T74_Option;
    let mut _28: *mut u8;
    let mut _29: *mut u8;
    let mut _31: *mut u8;
    let mut _32: u8;
    let mut _33: ();
    let mut _34: [u8; 32];
    let mut _35: bool;
    let mut _36: *mut u8;
    let mut _37: usize;
    let mut _38: u32;
    let mut _39: [u8; 4];
    let mut _40: u8;
    let mut _41: usize;
    let mut _42: usize;
    let mut _43: u8;
    let mut _44: usize;
    let mut _45: usize;
    let mut _46: usize;
    let mut _47: u8;
    let mut _48: usize;
    let mut _49: usize;
    let mut _50: usize;
    let mut _51: u8;
    let mut _52: usize;
    let mut _53: usize;
    let mut _54: usize;
    let mut _55: *mut u8;
    let mut _58: u32;
    let mut _59: ();
    let mut _61: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T78_Sha256>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<[u8; 32]>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            _2.cast::<T78_Sha256>().write(_0);
            _7 = _2.wrapping_add(104).cast::<u64>().read();
            _3 = f152_wrapping_mul(_7, 8u64);
            _8 = _2;
            _9 = f184_push(_8, 128u8);
            _11 = _2.wrapping_add(96).cast::<usize>().read();
            _10 = _11 <= 56usize;
            if _10 {
                _12 = _2.wrapping_add(96).cast::<usize>().read();
                _4 = rt::Int::sub(56usize, _12);
            } else {
                _13 = _2.wrapping_add(96).cast::<usize>().read();
                _4 = rt::Int::sub(120usize, _13);
            }
            _14 = 0usize;
            'b0: {
                'b1: {
                    _15 = _14;
                    'b2: {
                        'b3: {
                            _16 = _4;
                            'b4: {
                                'l5: loop {
                                    _17 = _15 < _16;
                                    if _17 {
                                        _18 = _15;
                                        _19 = _15.wrapping_add(1usize);
                                        _15 = _19;
                                        _20 = _2;
                                        _21 = f184_push(_20, 0u8);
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
            {
                let mut storage = core::mem::MaybeUninit::<[u8; 8]>::uninit();
                _24 = (&raw mut storage).cast::<u8>();
                _25 = f47_to_be_bytes(_3);
                _24.cast::<[u8; 8]>().write(_25);
                _23 = _24;
                _22 = f242_into_iter(_23);
                'b6: {
                    'b7: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T73_Iter>::uninit();
                            _26 = (&raw mut storage).cast::<u8>();
                            _26.cast::<T73_Iter>().write(_22);
                            'b8: {
                                'l9: loop {
                                    _28 = _26;
                                    _27 = f151_next(_28);
                                    _58 = rt::Enum::variant_of(&_27);
                                    match _58 as u32 {
                                        1 => {
                                            _29 = rt::field::<_, *mut u8>(&_27, 1, 0);
                                            _32 = _29.read();
                                            _31 = _2;
                                            _33 = f184_push(_31, _32);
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
                            _55 = _26;
                            _59 = f153_drop(_55);
                        }
                        break 'b6;
                    }
                }
            }
            _34 = [0u8; 32];
            _5.cast::<[u8; 32]>().write(_34);
            _6 = 0usize;
            'b10: {
                'l11: loop {
                    _35 = _6 < 8usize;
                    if _35 {
                        {
                            let mut storage = core::mem::MaybeUninit::<[u8; 4]>::uninit();
                            _36 = (&raw mut storage).cast::<u8>();
                            _37 = _6;
                            _61 = _2.wrapping_add(64).cast::<u32>().wrapping_add(_37).cast::<u8>();
                            _38 = _61.cast::<u32>().read();
                            _39 = f69_to_be_bytes(_38);
                            _36.cast::<[u8; 4]>().write(_39);
                            _41 = 0usize;
                            _61 = _36.wrapping_add(_41);
                            _40 = _61.read();
                            _42 = rt::Int::mul(4usize, _6);
                            _61 = _5.wrapping_add(_42);
                            _61.write(_40);
                            _44 = 1usize;
                            _61 = _36.wrapping_add(_44);
                            _43 = _61.read();
                            _46 = rt::Int::mul(4usize, _6);
                            _45 = rt::Int::add(_46, 1usize);
                            _61 = _5.wrapping_add(_45);
                            _61.write(_43);
                            _48 = 2usize;
                            _61 = _36.wrapping_add(_48);
                            _47 = _61.read();
                            _50 = rt::Int::mul(4usize, _6);
                            _49 = rt::Int::add(_50, 2usize);
                            _61 = _5.wrapping_add(_49);
                            _61.write(_47);
                            _52 = 3usize;
                            _61 = _36.wrapping_add(_52);
                            _51 = _61.read();
                            _54 = rt::Int::mul(4usize, _6);
                            _53 = rt::Int::add(_54, 3usize);
                            _61 = _5.wrapping_add(_53);
                            _61.write(_51);
                            _6 = rt::Int::add(_6, 1usize);
                        }
                    } else {
                        break 'b10;
                    }
                }
            }
            _1 = _5.cast::<[u8; 32]>().read();
        }
    }
    return _1;
}

/// `core::panicking::aborting_caller`
#[inline]
pub unsafe fn f187_aborting_caller(mut _0: T42_Location) -> T42_Location {
    let mut _1: T42_Location;
    _1 = _0;
    return _1;
}

/// `core::panicking::impl-Location::text`
pub unsafe fn f188_text(mut _0: *mut u8) -> T79_LocationText {
    let mut _1: T79_LocationText;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: T93_generated_5515cc7a453fbe40;
    let mut _5: [u8; 277];
    let mut _6: [u8; 277];
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: T0_RefSlice;
    let mut _11: T0_RefSlice;
    let mut _12: [u8; 256];
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T49_generated_5515cc7a453fbe40;
    let mut _16: T0_RefSlice;
    let mut _17: T49_generated_5515cc7a453fbe40;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: u8;
    let mut _21: usize;
    let mut _22: T91_MutSlice;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: usize;
    let mut _26: T0_RefSlice;
    let mut _27: usize;
    let mut _28: T91_MutSlice;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: u64;
    let mut _33: u64;
    let mut _34: usize;
    let mut _35: T91_MutSlice;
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
        _4 = T93_generated_5515cc7a453fbe40 { f0: _5, f1: 0usize };
        _6 = _4.f0;
        _2.cast::<[u8; 277]>().write(_6);
        _3 = _4.f1;
        'b0: {
            'b1: {
                _45 = <T42_Location as rt::Enum>::variant(_0, true);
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
                    _12 = f243_bytes_of(_7);
                    _9.cast::<[u8; 256]>().write(_12);
                    _14 = _9;
                    _13 = _14;
                    _44 = 256usize;
                    _10 = T0_RefSlice { f0: _13, f1: _44 };
                    _17 = f74_split_at(_10, 1usize);
                    _16 = _17.f1;
                    _19 = 0usize;
                    _48 = _9.wrapping_add(_19);
                    _20 = _48.read();
                    _18 = _20 as usize;
                    _15 = f74_split_at(_16, _18);
                    _11 = _15.f0;
                    _24 = _2;
                    _23 = _24;
                    _44 = 277usize;
                    _22 = T91_MutSlice { f0: _23, f1: _44 };
                    _25 = _3;
                    _44 = _11.f1;
                    _42 = _11.f0;
                    _26 = T0_RefSlice { f0: _42, f1: _44 };
                    _21 = f244_append(_22, _25, _26);
                    _3 = _21;
                    _30 = _2;
                    _29 = _30;
                    _44 = 277usize;
                    _28 = T91_MutSlice { f0: _29, f1: _44 };
                    _31 = _3;
                    _33 = rt::Int::shr(_8, 32i32 as u64);
                    _32 = rt::Int::add(_33, 1u64);
                    _27 = f245_append_number(_28, _31, _32);
                    _3 = _27;
                    _37 = _2;
                    _36 = _37;
                    _44 = 277usize;
                    _35 = T91_MutSlice { f0: _36, f1: _44 };
                    _38 = _3;
                    _40 = _8 & 4294967295u64;
                    _39 = rt::Int::add(_40, 1u64);
                    _34 = f245_append_number(_35, _38, _39);
                    _3 = _34;
                }
                break 'b0;
            }
        }
        _41 = _2.cast::<[u8; 277]>().read();
        _1 = T79_LocationText { f0: _41, f1: _3 };
    }
    return _1;
}

/// `core::panicking::impl-LocationText::as_bytes`
pub unsafe fn f189_as_bytes(mut _0: *mut u8) -> T0_RefSlice {
    let mut _1: T0_RefSlice;
    let mut _2: T0_RefSlice;
    let mut _3: T0_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T0_RefSlice;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T0_RefSlice;
    let mut _11: *mut u8;
    let mut _12: T0_RefSlice;
    let mut _13: usize;
    let mut _14: T49_generated_5515cc7a453fbe40;
    let mut _15: T0_RefSlice;
    let mut _16: *mut u8;
    let mut _18: usize;
    _5 = _0.wrapping_add(rt::pick(4, 8));
    _4 = _5;
    _18 = 277usize;
    _3 = T0_RefSlice { f0: _4, f1: _18 };
    _8 = _0.cast::<usize>().read();
    _9 = f52_len(_3);
    _7 = _8 <= _9;
    if _7 {
        {
            let mut storage = core::mem::MaybeUninit::<T49_generated_5515cc7a453fbe40>::uninit();
            _11 = (&raw mut storage).cast::<u8>();
            _12 = _3;
            _13 = _0.cast::<usize>().read();
            _14 = f74_split_at(_12, _13);
            _11.cast::<T49_generated_5515cc7a453fbe40>().write(_14);
            _18 = _11.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
            _16 = rt::non_null(_11.cast::<*mut u8>().read());
            _10 = T0_RefSlice { f0: _16, f1: _18 };
        }
        _18 = _10.f1;
        _16 = _10.f0;
        _6 = T0_RefSlice { f0: _16, f1: _18 };
    } else {
        _18 = _3.f1;
        _16 = _3.f0;
        _15 = T0_RefSlice { f0: _16, f1: _18 };
        _18 = _15.f1;
        _16 = _15.f0;
        _6 = T0_RefSlice { f0: _16, f1: _18 };
    }
    _18 = _6.f1;
    _16 = _6.f0;
    _2 = T0_RefSlice { f0: _16, f1: _18 };
    _18 = _2.f1;
    _16 = _2.f0;
    _1 = T0_RefSlice { f0: _16, f1: _18 };
    return _1;
}

/// `core::panicking::abort_at`
#[inline(never)]
pub unsafe fn f190_abort_at(mut _0: T7_RefStr, mut _1: T0_RefSlice) -> T68_generated_7f443bcd057b90f4 {
    let mut _2: T68_generated_7f443bcd057b90f4;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T0_RefSlice;
    let mut _6: [u8; 1024];
    let mut _7: T91_MutSlice;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T0_RefSlice;
    let mut _11: T0_RefSlice;
    let mut _12: T7_RefStr;
    let mut _13: *mut u8;
    let mut _14: T0_RefSlice;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: T91_MutSlice;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: usize;
    let mut _22: T0_RefSlice;
    let mut _23: T0_RefSlice;
    let mut _24: T7_RefStr;
    let mut _25: *mut u8;
    let mut _26: T0_RefSlice;
    let mut _27: usize;
    let mut _28: T91_MutSlice;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: T0_RefSlice;
    let mut _33: T0_RefSlice;
    let mut _34: T7_RefStr;
    let mut _35: *mut u8;
    let mut _36: T0_RefSlice;
    let mut _37: usize;
    let mut _38: T91_MutSlice;
    let mut _39: *mut u8;
    let mut _40: *mut u8;
    let mut _41: usize;
    let mut _42: T0_RefSlice;
    let mut _43: usize;
    let mut _44: T91_MutSlice;
    let mut _45: *mut u8;
    let mut _46: *mut u8;
    let mut _47: usize;
    let mut _48: T0_RefSlice;
    let mut _49: T0_RefSlice;
    let mut _50: T7_RefStr;
    let mut _51: *mut u8;
    let mut _52: T0_RefSlice;
    let mut _53: usize;
    let mut _54: T91_MutSlice;
    let mut _55: *mut u8;
    let mut _56: *mut u8;
    let mut _57: usize;
    let mut _58: T0_RefSlice;
    let mut _59: T0_RefSlice;
    let mut _60: usize;
    let mut _61: T91_MutSlice;
    let mut _62: *mut u8;
    let mut _63: *mut u8;
    let mut _64: usize;
    let mut _65: T0_RefSlice;
    let mut _66: T0_RefSlice;
    let mut _67: T7_RefStr;
    let mut _68: *mut u8;
    let mut _69: T0_RefSlice;
    let mut _70: *mut u8;
    let mut _71: *mut u8;
    let mut _72: bool;
    let mut _73: bool;
    let mut _74: usize;
    let mut _75: usize;
    let mut _76: T0_RefSlice;
    let mut _77: *mut u8;
    let mut _78: T68_generated_7f443bcd057b90f4;
    let mut _79: T49_generated_5515cc7a453fbe40;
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
        _7 = T91_MutSlice { f0: _8, f1: _82 };
        _13 = S10_string_0.get();
        _82 = 8usize;
        _14 = T0_RefSlice { f0: _13, f1: _82 };
        _12 = T7_RefStr { f0: _14 };
        _11 = f44_as_bytes(_12);
        _82 = _11.f1;
        _80 = _11.f0;
        _10 = T0_RefSlice { f0: _80, f1: _82 };
        _4 = f244_append(_7, 0usize, _10);
        _16 = f52_len(_1);
        _15 = _16 == 0usize;
        if _15 {
            _20 = _3;
            _19 = _20;
            _82 = 1024usize;
            _18 = T91_MutSlice { f0: _19, f1: _82 };
            _21 = _4;
            _25 = S11_string_1.get();
            _82 = 2usize;
            _26 = T0_RefSlice { f0: _25, f1: _82 };
            _24 = T7_RefStr { f0: _26 };
            _23 = f44_as_bytes(_24);
            _82 = _23.f1;
            _80 = _23.f0;
            _22 = T0_RefSlice { f0: _80, f1: _82 };
            _17 = f244_append(_18, _21, _22);
            _4 = _17;
        } else {
            _30 = _3;
            _29 = _30;
            _82 = 1024usize;
            _28 = T91_MutSlice { f0: _29, f1: _82 };
            _31 = _4;
            _35 = S12_string_2.get();
            _82 = 4usize;
            _36 = T0_RefSlice { f0: _35, f1: _82 };
            _34 = T7_RefStr { f0: _36 };
            _33 = f44_as_bytes(_34);
            _82 = _33.f1;
            _80 = _33.f0;
            _32 = T0_RefSlice { f0: _80, f1: _82 };
            _27 = f244_append(_28, _31, _32);
            _4 = _27;
            _40 = _3;
            _39 = _40;
            _82 = 1024usize;
            _38 = T91_MutSlice { f0: _39, f1: _82 };
            _41 = _4;
            _82 = _1.f1;
            _80 = _1.f0;
            _42 = T0_RefSlice { f0: _80, f1: _82 };
            _37 = f244_append(_38, _41, _42);
            _4 = _37;
            _46 = _3;
            _45 = _46;
            _82 = 1024usize;
            _44 = T91_MutSlice { f0: _45, f1: _82 };
            _47 = _4;
            _51 = S13_string_3.get();
            _82 = 2usize;
            _52 = T0_RefSlice { f0: _51, f1: _82 };
            _50 = T7_RefStr { f0: _52 };
            _49 = f44_as_bytes(_50);
            _82 = _49.f1;
            _80 = _49.f0;
            _48 = T0_RefSlice { f0: _80, f1: _82 };
            _43 = f244_append(_44, _47, _48);
            _4 = _43;
        }
        _56 = _3;
        _55 = _56;
        _82 = 1024usize;
        _54 = T91_MutSlice { f0: _55, f1: _82 };
        _57 = _4;
        _59 = f44_as_bytes(_0);
        _82 = _59.f1;
        _80 = _59.f0;
        _58 = T0_RefSlice { f0: _80, f1: _82 };
        _53 = f244_append(_54, _57, _58);
        _4 = _53;
        _63 = _3;
        _62 = _63;
        _82 = 1024usize;
        _61 = T91_MutSlice { f0: _62, f1: _82 };
        _64 = _4;
        _68 = S14_string_4.get();
        _82 = 1usize;
        _69 = T0_RefSlice { f0: _68, f1: _82 };
        _67 = T7_RefStr { f0: _69 };
        _66 = f44_as_bytes(_67);
        _82 = _66.f1;
        _80 = _66.f0;
        _65 = T0_RefSlice { f0: _80, f1: _82 };
        _60 = f244_append(_61, _64, _65);
        _4 = _60;
        _71 = _3;
        _70 = _71;
        _82 = 1024usize;
        _5 = T0_RefSlice { f0: _70, f1: _82 };
        'b0: {
            'b1: {
                _72 = 0usize < _4;
                if _72 {
                } else {
                    break 'b1;
                }
                _74 = _4;
                _75 = f52_len(_5);
                _73 = _74 <= _75;
                if _73 {
                } else {
                    break 'b1;
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T49_generated_5515cc7a453fbe40>::uninit();
                    _77 = (&raw mut storage).cast::<u8>();
                    _79 = f74_split_at(_5, _4);
                    _77.cast::<T49_generated_5515cc7a453fbe40>().write(_79);
                    _82 = _77.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
                    _80 = rt::non_null(_77.cast::<*mut u8>().read());
                    _76 = T0_RefSlice { f0: _80, f1: _82 };
                    _78 = f246_report(_76);
                }
                rt::unreachable();
            }
        }
        _2 = f247_abort();
    }
    return _2;
}

/// `alloc::vec::buffer::allocate_in<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f191_allocate_in(mut _0: *mut u8, mut _1: usize) -> T80_Result {
    let mut _2: T80_Result;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T80_Result;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: T80_Result;
    let mut _12: T81_AllocError;
    let mut _13: T89_Result;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: T81_AllocError;
    let mut _23: u32;
    _3 = _1 == 0usize;
    if _3 {
        _4 = f109_dangling_address();
        _8 = core::ptr::without_provenance_mut::<u8>(0usize);
        _7 = _8.with_addr(_4);
        _6 = _7;
        _5 = T80_Result::v0(_6);
        return _5;
    }
    _10 = f238_max_count();
    _9 = _1 > _10;
    if _9 {
        _12 = T81_AllocError {  };
        _11 = T80_Result::v1(_12);
        return _11;
    }
    _15 = size_of::<u8>();
    _14 = rt::Int::mul(_1, _15);
    _16 = align_of::<u8>();
    _13 = f248_allocate(_0, _14, _16);
    _23 = rt::Enum::variant_of(&_13);
    match _23 as u32 {
        0 => {
            _17 = rt::field::<_, *mut u8>(&_13, 0, rt::pick(4, 8));
            _18 = _17;
            _2 = T80_Result::v0(_18);
        }
        1 => {
            _19 = rt::field::<_, T81_AllocError>(&_13, 1, rt::pick(4, 8));
            _2 = T80_Result::v1(_19);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `alloc::alloc::out_of_memory`
#[inline(never)]
pub unsafe fn f192_out_of_memory() -> T68_generated_7f443bcd057b90f4 {
    let mut _0: T68_generated_7f443bcd057b90f4;
    rt::abort();
    return _0;
}

/// `alloc::vec::shifting::impl-Vec-T-A::move_tail_to<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f193_move_tail_to(mut _0: *mut u8, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: usize;
    _5 = _0;
    _3 = _5;
    _6 = _2;
    _4 = _6;
    _9 = _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = rt::Int::sub(_9, _1);
    _10 = _2.wrapping_add(rt::pick(12, 24));
    _11 = f233_make_room(_4, _10, _7);
    _8 = _4.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _14 = rt::non_null(_3.cast::<*mut u8>().read());
    _13 = f97_slot(_14, _1);
    _12 = _13;
    _16 = rt::non_null(_4.cast::<*mut u8>().read());
    _15 = f97_slot(_16, _8);
    _17 = f249_copy_nonoverlapping(_12, _15, _7);
    _3.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_1);
    _18 = rt::Int::add(_8, _7);
    _4.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_18);
    return ();
}

/// `core::ops::impl-Drop-for-T::drops_nothing<u8>`
#[inline]
pub unsafe fn f194_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = true;
    return _0;
}

/// `core::ops::impl-Drop-for-T::drop<u8>`
#[inline]
pub unsafe fn f195_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::alloc::impl-Allocator-for-Global::deallocate`
#[inline]
pub unsafe fn f196_deallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: ();
    _5 = S9_LEDGER.get();
    _4 = _5;
    _6 = f250_give_back(_1, _2, _3);
    return ();
}

/// `kodecs_rtmp_wire::chunk::impl-Reader-a::basic`
pub unsafe fn f197_basic(mut _0: *mut u8) -> T83_Option {
    let mut _1: T83_Option;
    let mut _2: u8;
    let mut _3: u32;
    let mut _4: T94_Option;
    let mut _5: *mut u8;
    let mut _6: u8;
    let mut _7: T83_Option;
    let mut _8: u8;
    let mut _9: u8;
    let mut _10: u32;
    let mut _11: u8;
    let mut _12: T94_Option;
    let mut _13: *mut u8;
    let mut _14: u8;
    let mut _15: T83_Option;
    let mut _16: u32;
    let mut _17: u32;
    let mut _18: u8;
    let mut _19: T94_Option;
    let mut _20: *mut u8;
    let mut _21: u32;
    let mut _22: u32;
    let mut _23: u8;
    let mut _24: T94_Option;
    let mut _25: *mut u8;
    let mut _26: u8;
    let mut _27: T83_Option;
    let mut _28: u8;
    let mut _29: T83_Option;
    let mut _30: u8;
    let mut _31: T84_generated_5515cc7a453fbe40;
    let mut _32: u8;
    let mut _36: u32;
    _5 = _0;
    _4 = f251_byte(_5);
    _36 = rt::Enum::variant_of(&_4);
    match _36 as u32 {
        1 => {
            _6 = rt::field::<_, u8>(&_4, 1, 1);
            _2 = _6;
        }
        0 => {
            _7 = T83_Option::v0();
            return _7;
        }
        _ => {
            rt::unreachable();
        }
    }
    _8 = rt::Int::rem(_2, 64u8);
    _9 = _8;
    match _9 as u8 {
        0 => {
            _13 = _0;
            _12 = f251_byte(_13);
            _36 = rt::Enum::variant_of(&_12);
            match _36 as u32 {
                1 => {
                    _14 = rt::field::<_, u8>(&_12, 1, 1);
                    _11 = _14;
                }
                0 => {
                    _15 = T83_Option::v0();
                    return _15;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _10 = _11 as u32;
            _3 = rt::Int::add(_10, 64u32);
        }
        1 => {
            _20 = _0;
            _19 = f251_byte(_20);
            _36 = rt::Enum::variant_of(&_19);
            match _36 as u32 {
                1 => {
                    _26 = rt::field::<_, u8>(&_19, 1, 1);
                    _18 = _26;
                }
                0 => {
                    _27 = T83_Option::v0();
                    return _27;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _17 = _18 as u32;
            _16 = rt::Int::add(_17, 64u32);
            _25 = _0;
            _24 = f251_byte(_25);
            _36 = rt::Enum::variant_of(&_24);
            match _36 as u32 {
                1 => {
                    _28 = rt::field::<_, u8>(&_24, 1, 1);
                    _23 = _28;
                }
                0 => {
                    _29 = T83_Option::v0();
                    return _29;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _22 = _23 as u32;
            _21 = rt::Int::mul(_22, 256u32);
            _3 = rt::Int::add(_16, _21);
        }
        _ => {
            _30 = _8;
            _3 = _30 as u32;
        }
    }
    _32 = rt::Int::div(_2, 64u8);
    _31 = T84_generated_5515cc7a453fbe40 { f0: _32, f1: _3 };
    _1 = T83_Option::v1(_31);
    return _1;
}

/// `core::option::impl-Option-T::is_none<usize>`
#[inline]
pub unsafe fn f198_is_none(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T46_Option as rt::Enum>::variant(_0, true);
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

/// `core::option::impl-Option-T::is_some<kodecs_rtmp_wire::chunk::Assembly>`
#[inline]
pub unsafe fn f199_is_some(mut _0: *mut u8) -> bool {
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

/// `kodecs_rtmp_wire::chunk::impl-Reader-a::header`
pub unsafe fn f200_header(mut _0: *mut u8, mut _1: u8, mut _2: bool, mut _3: *mut u8) -> bool {
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T95_Option;
    {
        let mut storage = core::mem::MaybeUninit::<T95_Option>::uninit();
        _6 = (&raw mut storage).cast::<u8>();
        _9 = _3;
        _8 = _0;
        _10 = f252_fields(_8, _1, _2, _9);
        _6.cast::<T95_Option>().write(_10);
        _5 = _6;
        _4 = f253_is_some(_5);
    }
    return _4;
}

/// `alloc::vec::impl-Vec-T-A::push<kodecs_rtmp_wire::chunk::Stream, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f201_push(mut _0: *mut u8, mut _1: T44_Stream) -> () {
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
        _8 = size_of::<T44_Stream>();
        _7 = f95_doubled(_4, _8);
        _10 = _0.wrapping_add(rt::pick(12, 24));
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f254_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f206_slot(_13, _4);
    _12.cast::<T44_Stream>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_15);
    return ();
}

/// `kodecs_rtmp_wire::header::impl-Header::continues`
pub unsafe fn f202_continues(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: u32;
    let mut _8: u32;
    let mut _9: u8;
    let mut _10: u8;
    let mut _11: u32;
    let mut _12: u32;
    let mut _13: u32;
    let mut _14: u32;
    'b0: {
        'b1: {
            _7 = _0.wrapping_add(8).cast::<u32>().read();
            _8 = _1.wrapping_add(8).cast::<u32>().read();
            _3 = _7 == _8;
            if _3 {
            } else {
                break 'b1;
            }
            _9 = _0.wrapping_add(16).read();
            _10 = _1.wrapping_add(16).read();
            _4 = _9 == _10;
            if _4 {
            } else {
                break 'b1;
            }
            _11 = _0.wrapping_add(12).cast::<u32>().read();
            _12 = _1.wrapping_add(12).cast::<u32>().read();
            _5 = _11 == _12;
            if _5 {
            } else {
                break 'b1;
            }
            _13 = _0.cast::<u32>().read();
            _14 = _1.cast::<u32>().read();
            _6 = _13 == _14;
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

/// `kodecs_rtmp_wire::chunk::grow`
pub unsafe fn f203_grow(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: *mut u8;
    let mut _19: ();
    _5 = _0;
    _4 = f57_len(_5);
    _3 = rt::Int::add(_4, _1);
    _8 = _0;
    _7 = f255_capacity(_8);
    _6 = _3 > _7;
    if _6 {
        _13 = _0;
        _12 = f255_capacity(_13);
        _11 = f256_saturating_mul(_12, 2usize);
        _10 = f163_max(_11, _3);
        _9 = f73_min(_10, _2);
        _18 = _0;
        _17 = f57_len(_18);
        _16 = rt::Int::sub(_9, _17);
        _15 = _0;
        _19 = f257_reserve_exact(_15, _16);
    }
    return ();
}

/// `core::option::Option::impl-Drop::drop<kodecs_rtmp_wire::chunk::Assembly, impl kodecs_rtmp_wire::chunk::Assembly::impl-Drop>`
#[inline]
pub unsafe fn f204_drop(mut _0: *mut u8) -> () {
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
            _5 = f258_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::ops::Drop::drops_nothing<kodecs_rtmp_wire::chunk::Stream, impl kodecs_rtmp_wire::chunk::Stream::impl-Drop>`
#[inline]
pub unsafe fn f205_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = false;
    return _0;
}

/// `alloc::vec::slot<kodecs_rtmp_wire::chunk::Stream>`
#[inline]
pub unsafe fn f206_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T44_Stream>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `kodecs_rtmp_wire::chunk::Stream::impl-Drop::drop`
#[inline]
pub unsafe fn f207_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(24);
    _5 = f204_drop(_1);
    return ();
}

/// `core::slice::from_raw_parts<kodecs_rtmp_wire::chunk::Stream>`
#[inline]
pub unsafe fn f208_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T72_RefSlice {
    let mut _2: T72_RefSlice;
    let mut _3: T72_RefSlice;
    let mut _4: T72_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T72_RefSlice { f0: _5, f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T72_RefSlice { f0: _6, f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T72_RefSlice { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::loading::store_u32`
#[inline(always)]
pub unsafe fn f209_store_u32(mut _0: *mut u8, mut _1: u32) -> u16 {
    let mut _2: u16;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: [u8; 2];
    _3 = _0;
    _3.cast::<u32>().write_unaligned(_1);
    _4 = ();
    _5 = [1u8, 0u8];
    _2 = rt::transmute::<[u8; 2], u16>(_5);
    return _2;
}

/// `core::num::bits::impl-u32::scatter`
#[inline(never)]
#[cold]
pub unsafe fn f210_scatter(mut _0: u32) -> [u8; 4] {
    let mut _1: [u8; 4];
    let mut _2: u8;
    let mut _3: u8;
    let mut _4: u32;
    let mut _5: u8;
    let mut _6: u32;
    let mut _7: u8;
    let mut _8: u32;
    _2 = _0 as u8;
    _4 = rt::Int::shr(_0, 8i32 as u64);
    _3 = _4 as u8;
    _6 = rt::Int::shr(_0, 16i32 as u64);
    _5 = _6 as u8;
    _8 = rt::Int::shr(_0, 24i32 as u64);
    _7 = _8 as u8;
    _1 = [_2, _3, _5, _7];
    return _1;
}

/// `kodecs_rtmp_wire::cases::tag`
pub unsafe fn f211_tag(mut _0: T6_Value) -> u8 {
    let mut _1: u8;
    let mut _2: bool;
    let mut _6: u32;
    _6 = rt::Enum::variant_of(&_0);
    match _6 as u32 {
        0 => {
            _1 = 0u8;
        }
        1 => {
            _2 = rt::field::<_, bool>(&_0, 1, 1);
            if _2 {
                _1 = 2u8;
            } else {
                _1 = 1u8;
            }
        }
        2 => {
            _1 = 3u8;
        }
        3 => {
            _1 = 4u8;
        }
        4 => {
            _1 = 5u8;
        }
        5 => {
            _1 = 6u8;
        }
        6 => {
            _1 = 7u8;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `kodecs_rtmp_wire::cases::put_properties`
pub unsafe fn f212_put_properties(mut _0: T8_Properties, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T96_Option;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: T9_Result;
    let mut _9: *mut u8;
    let mut _10: T11_Property;
    let mut _11: T7_RefStr;
    let mut _12: T6_Value;
    let mut _13: T97_generated_5515cc7a453fbe40;
    let mut _14: T7_RefStr;
    let mut _15: *mut u8;
    let mut _16: T6_Value;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: ();
    let mut _21: *mut u8;
    let mut _22: T0_RefSlice;
    let mut _23: T0_RefSlice;
    let mut _24: ();
    let mut _25: T6_Value;
    let mut _26: *mut u8;
    let mut _27: ();
    let mut _28: bool;
    let mut _29: *mut u8;
    let mut _30: T96_Option;
    let mut _31: T3_Amf0Error;
    let mut _32: T3_Amf0Error;
    let mut _33: *mut u8;
    let mut _34: ();
    let mut _35: *mut u8;
    let mut _36: ();
    let mut _37: T7_RefStr;
    let mut _38: *mut u8;
    let mut _39: T4_Result;
    let mut _40: T6_Value;
    let mut _42: *mut u8;
    let mut _43: u8;
    let mut _44: ();
    let mut _45: *mut u8;
    let mut _46: ();
    let mut _47: T3_Amf0Error;
    let mut _48: T3_Amf0Error;
    let mut _49: *mut u8;
    let mut _50: ();
    let mut _51: *mut u8;
    let mut _53: usize;
    let mut _54: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T8_Properties>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_Option>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _3.cast::<T8_Properties>().write(_0);
            _5 = T96_Option::v0();
            _4.cast::<T96_Option>().write(_5);
            'b0: {
                'l1: loop {
                    {
                        let mut storage = core::mem::MaybeUninit::<T9_Result>::uninit();
                        _6 = (&raw mut storage).cast::<u8>();
                        _7 = _3;
                        _8 = f3_next(_7);
                        _6.cast::<T9_Result>().write(_8);
                        _54 = <T9_Result as rt::Enum>::variant(_6, true);
                        match _54 as u32 {
                            0 => {
                                _54 = <T10_Option as rt::Enum>::variant(_6, true);
                                match _54 as u32 {
                                    1 => {
                                        {
                                            let mut storage = core::mem::MaybeUninit::<T11_Property>::uninit();
                                            _9 = (&raw mut storage).cast::<u8>();
                                            _10 = _6.cast::<T11_Property>().read();
                                            _9.cast::<T11_Property>().write(_10);
                                            _15 = _9;
                                            _14 = f5_name(_15);
                                            _17 = _9;
                                            _16 = f6_value(_17);
                                            _13 = T97_generated_5515cc7a453fbe40 { f0: _14, f1: _16 };
                                            _11 = _13.f0;
                                            _12 = _13.f1;
                                            _18 = _2;
                                            _19 = f46_push(_18, 1u8);
                                            _23 = f44_as_bytes(_11);
                                            _53 = _23.f1;
                                            _51 = _23.f0;
                                            _22 = T0_RefSlice { f0: _51, f1: _53 };
                                            _21 = _2;
                                            _24 = f81_put_bytes(_21, _22);
                                            _25 = _12;
                                            _26 = _2;
                                            _27 = f143_put_value(_25, _1, _26);
                                            _29 = _4;
                                            _28 = f259_is_none(_29);
                                            if _28 {
                                                _30 = T96_Option::v1(_11);
                                                _4.cast::<T96_Option>().write(_30);
                                            }
                                        }
                                    }
                                    0 => {
                                        break 'b0;
                                    }
                                    _ => {
                                        rt::unreachable();
                                    }
                                }
                            }
                            1 => {
                                _31 = _6.cast::<T3_Amf0Error>().read();
                                _32 = _31;
                                _33 = _2;
                                _34 = f76_put_error(_32, _33);
                                return ();
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                }
            }
            _35 = _2;
            _36 = f46_push(_35, 0u8);
            'b2: {
                'b3: {
                    _54 = <T96_Option as rt::Enum>::variant(_4, true);
                    match _54 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _37 = _4.cast::<T7_RefStr>().read();
                    {
                        let mut storage = core::mem::MaybeUninit::<T4_Result>::uninit();
                        _38 = (&raw mut storage).cast::<u8>();
                        _39 = f4_get(_0, _37);
                        _38.cast::<T4_Result>().write(_39);
                        _54 = <T4_Result as rt::Enum>::variant(_38, true);
                        match _54 as u32 {
                            0 => {
                                _54 = <T5_Option as rt::Enum>::variant(_38, true);
                                match _54 as u32 {
                                    1 => {
                                        _40 = _38.cast::<T6_Value>().read();
                                        _43 = f211_tag(_40);
                                        _42 = _2;
                                        _44 = f46_push(_42, _43);
                                    }
                                    0 => {
                                        _45 = _2;
                                        _46 = f46_push(_45, 255u8);
                                    }
                                    _ => {
                                        rt::unreachable();
                                    }
                                }
                            }
                            1 => {
                                _47 = _38.wrapping_add(1).cast::<T3_Amf0Error>().read();
                                _48 = _47;
                                _49 = _2;
                                _50 = f76_put_error(_48, _49);
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                    break 'b2;
                }
            }
        }
    }
    return ();
}

/// `core::num::bytes::impl-u32::from_be_bytes`
#[inline]
pub unsafe fn f213_from_be_bytes(mut _0: [u8; 4]) -> u32 {
    let mut _1: u32;
    let mut _2: u32;
    _2 = f260_from_le_bytes(_0);
    _1 = f136_swap_bytes(_2);
    return _1;
}

/// `core::option::Option::impl-Drop::drop<kodecs_rtmp_wire::chunk::Message, impl kodecs_rtmp_wire::chunk::Message::impl-Drop>`
#[inline]
pub unsafe fn f214_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T28_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0;
            _5 = f38_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `kodecs_rtmp_wire::chunk::ChunkError::impl-Drop::drop`
#[inline]
pub unsafe fn f215_drop(mut _0: *mut u8) -> () {
    let mut _4: u32;
    _4 = <T30_ChunkError as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            return ();
        }
        2 => {
            return ();
        }
        3 => {
            return ();
        }
        4 => {
            return ();
        }
        5 => {
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<u8>`
pub unsafe fn f216_iter(mut _0: T0_RefSlice) -> T73_Iter {
    let mut _1: T73_Iter;
    let mut _2: T0_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T0_RefSlice { f0: _3, f1: _5 };
    _1 = T73_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::str::utf8::automaton::ROWS`
#[inline]
pub unsafe fn f217_ROWS() -> *mut u8 {
    let mut _0: *mut u8;
    let mut _1: *mut u8;
    _1 = S15_promoted_0.get();
    _0 = _1;
    return _0;
}

/// `core::str::utf8::automaton::ascii_start`
#[inline]
pub unsafe fn f218_ascii_start(mut _0: T0_RefSlice) -> usize {
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T0_RefSlice;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    _2 = 0usize;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _6 = f52_len(_0);
                    _5 = rt::Int::sub(_6, _2);
                    _3 = _5 >= 128usize;
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    _12 = _0.f1;
                    _10 = _0.f0;
                    _7 = T0_RefSlice { f0: _10, f1: _12 };
                    _9 = _2;
                    _8 = rt::Int::add(_9, 128usize);
                    _4 = f261_is_ascii_stride(_7, _8);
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
#[inline]
pub unsafe fn f219_is_ascii_block(mut _0: T0_RefSlice, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: T0_RefSlice;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: T0_RefSlice;
    let mut _8: *mut u8;
    let mut _10: usize;
    _10 = _0.f1;
    _8 = _0.f0;
    _4 = T0_RefSlice { f0: _8, f1: _10 };
    _5 = rt::Int::sub(_1, 8usize);
    _3 = f222_is_ascii_word(_4, _5);
    _10 = _0.f1;
    _8 = _0.f0;
    _7 = T0_RefSlice { f0: _8, f1: _10 };
    _6 = f222_is_ascii_word(_7, _1);
    _2 = _3 & _6;
    return _2;
}

/// `core::str::utf8::automaton::is_ascii_tail`
#[inline]
pub unsafe fn f220_is_ascii_tail(mut _0: T0_RefSlice, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: T0_RefSlice;
    let mut _10: usize;
    let mut _11: bool;
    let mut _12: T0_RefSlice;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: T0_RefSlice;
    let mut _16: bool;
    let mut _17: bool;
    let mut _18: usize;
    let mut _19: u8;
    let mut _20: *mut u8;
    let mut _22: usize;
    let mut _26: *mut u8;
    _3 = f52_len(_0);
    _6 = rt::Int::sub(_3, _1);
    _5 = _6 >= 8usize;
    if _5 {
        _22 = _0.f1;
        _20 = _0.f0;
        _9 = T0_RefSlice { f0: _20, f1: _22 };
        _10 = rt::Int::add(_1, 8usize);
        _8 = f222_is_ascii_word(_9, _10);
        _22 = _0.f1;
        _20 = _0.f0;
        _12 = T0_RefSlice { f0: _20, f1: _22 };
        _11 = f222_is_ascii_word(_12, _3);
        _7 = _8 & _11;
        return _7;
    }
    _13 = _3 >= 8usize;
    if _13 {
        _22 = _0.f1;
        _20 = _0.f0;
        _15 = T0_RefSlice { f0: _20, f1: _22 };
        _14 = f222_is_ascii_word(_15, _3);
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
pub unsafe fn f221_last_start(mut _0: T0_RefSlice, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: u8;
    let mut _8: *mut u8;
    let mut _10: usize;
    let mut _14: *mut u8;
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
                    _5 = f262_is_continuation(_7);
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
#[inline(always)]
pub unsafe fn f222_is_ascii_word(mut _0: T0_RefSlice, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: T0_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T0_RefSlice { f0: _6, f1: _8 };
    _4 = f263_read_u64(_5, _1);
    _3 = _4 & 9259542123273814144u64;
    _2 = _3 == 0u64;
    return _2;
}

/// `core::str::utf8::byte_at`
#[inline]
pub unsafe fn f223_byte_at(mut _0: T0_RefSlice, mut _1: usize) -> u32 {
    let mut _2: u32;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    let mut _13: *mut u8;
    _4 = f52_len(_0);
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
pub unsafe fn f224_combine(mut _0: u32, mut _1: u32, mut _2: u32, mut _3: u32) -> T75_Result {
    let mut _4: T75_Result;
    let mut _5: u32;
    let mut _6: u32;
    let mut _7: bool;
    let mut _8: T75_Result;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: T75_Result;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: bool;
    let mut _18: T75_Result;
    let mut _19: bool;
    let mut _20: T75_Result;
    let mut _21: u32;
    let mut _22: u32;
    let mut _23: u32;
    let mut _24: u32;
    let mut _25: bool;
    let mut _26: bool;
    let mut _27: T75_Result;
    let mut _28: bool;
    let mut _29: T75_Result;
    let mut _30: u32;
    let mut _31: u32;
    let mut _32: u32;
    let mut _33: u32;
    let mut _34: u32;
    let mut _35: u32;
    let mut _36: u32;
    let mut _37: bool;
    let mut _38: bool;
    let mut _39: T75_Result;
    let mut _40: u32;
    let mut _41: u32;
    let mut _42: u32;
    let mut _43: u32;
    let mut _44: u32;
    let mut _45: u32;
    let mut _46: u32;
    let mut _47: u32;
    let mut _48: u32;
    let mut _49: u32;
    _7 = _0 < 128u32;
    if _7 {
        _8 = T75_Result::v0(_0);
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
            _11 = T75_Result::v1(0usize);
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
            _18 = T75_Result::v1(1usize);
            return _18;
        }
    }
    _19 = _0 < 224u32;
    if _19 {
        _23 = rt::Int::sub(_0, 192u32);
        _22 = rt::Int::mul(_23, 64u32);
        _24 = rt::Int::sub(_1, 128u32);
        _21 = rt::Int::add(_22, _24);
        _20 = T75_Result::v0(_21);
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
            _27 = T75_Result::v1(2usize);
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
        _29 = T75_Result::v0(_30);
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
            _39 = T75_Result::v1(3usize);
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
    _4 = T75_Result::v0(_40);
    return _4;
}

/// `core::char::impl-char::from_u32`
#[inline]
pub unsafe fn f225_from_u32(mut _0: u32) -> T88_Option {
    let mut _1: T88_Option;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: u32;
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
            _6 = f264_from_u32_unchecked(_0);
            _1 = T88_Option::v1(_6);
            break 'b0;
        }
        'b5: {
            _1 = T88_Option::v0();
            break 'b0;
        }
    }
    return _1;
}

/// `core::cmp::scalars::are_long`
#[inline]
pub unsafe fn f226_are_long(mut _0: T0_RefSlice, mut _1: T0_RefSlice) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    'b0: {
        'b1: {
            _5 = f52_len(_0);
            _3 = 256usize <= _5;
            if _3 {
            } else {
                break 'b1;
            }
            _6 = f52_len(_1);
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
pub unsafe fn f227_eq_by_blocks(mut _0: T0_RefSlice, mut _1: T0_RefSlice) -> T76_Result {
    let mut _2: T76_Result;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: T76_Result;
    let mut _9: bool;
    let mut _10: T0_RefSlice;
    let mut _11: T0_RefSlice;
    let mut _12: *mut u8;
    let mut _14: usize;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _5 = f52_len(_0);
                    _3 = _5 < 16usize;
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _6 = f52_len(_0);
                _7 = f52_len(_1);
                _4 = _6 != _7;
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _8 = T76_Result::v1(true);
            return _8;
        }
    }
    _14 = _0.f1;
    _12 = _0.f0;
    _10 = T0_RefSlice { f0: _12, f1: _14 };
    _14 = _1.f1;
    _12 = _1.f0;
    _11 = T0_RefSlice { f0: _12, f1: _14 };
    _9 = f265_are_equal(_10, _11);
    _2 = T76_Result::v0(_9);
    return _2;
}

/// `core::slice::comparing::are_equal`
#[inline]
pub unsafe fn f228_are_equal(mut _0: T0_RefSlice, mut _1: T0_RefSlice) -> bool {
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: i8;
    let mut _7: T0_RefSlice;
    let mut _8: T0_RefSlice;
    let mut _9: *mut u8;
    let mut _11: usize;
    _3 = f52_len(_0);
    _5 = f52_len(_1);
    _4 = _3 != _5;
    if _4 {
        return false;
    }
    _11 = _0.f1;
    _9 = _0.f0;
    _7 = T0_RefSlice { f0: _9, f1: _11 };
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T0_RefSlice { f0: _9, f1: _11 };
    _6 = f266_compare_starts(_7, _8, _3);
    _2 = _6 == 0i8;
    return _2;
}

/// `alloc::vec::buffer::resize<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline(never)]
pub unsafe fn f229_resize(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> T89_Result {
    let mut _6: T89_Result;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: T89_Result;
    let mut _14: T81_AllocError;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _18: T89_Result;
    let mut _19: T81_AllocError;
    let mut _20: bool;
    let mut _21: T89_Result;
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
            _14 = T81_AllocError {  };
            _13 = T89_Result::v1(_14);
            return _13;
        }
        _15 = _4 != 0usize;
        if _15 {
            _17 = rt::Int::div(_10, _4);
            _16 = _3 > _17;
            if _16 {
                _19 = T81_AllocError {  };
                _18 = T89_Result::v1(_19);
                return _18;
            }
        }
    }
    _20 = _2 == 0usize;
    if _20 {
        _22 = rt::Int::mul(_3, _4);
        _21 = f248_allocate(_0, _22, _5);
        return _21;
    }
    _23 = rt::Int::mul(_2, _4);
    _24 = rt::Int::mul(_3, _4);
    _6 = f267_reallocate(_0, _1, _23, _24, _5);
    return _6;
}

/// `core::slice::views::empty_mut<u8>`
#[inline]
pub unsafe fn f230_empty_mut() -> T91_MutSlice {
    let mut _0: T91_MutSlice;
    let mut _1: T91_MutSlice;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T91_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[u8; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T91_MutSlice { f0: _6, f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T91_MutSlice { f0: _7, f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T91_MutSlice { f0: _7, f1: _9 };
    return _0;
}

/// `core::clone::copy_in_bulk<u8>`
#[inline]
pub unsafe fn f231_copy_in_bulk(mut _0: T77_MutSlice, mut _1: T0_RefSlice) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T98_RefSlice;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _10: T77_MutSlice;
    let mut _11: T0_RefSlice;
    let mut _12: ();
    let mut _13: *mut u8;
    let mut _15: usize;
    _15 = _0.f1;
    _13 = _0.f0;
    _5 = T98_RefSlice { f0: _13, f1: _15 };
    _4 = f268_len(_5);
    _6 = f52_len(_1);
    _3 = _4 != _6;
    if _3 {
        return false;
    }
    _8 = f52_len(_1);
    _7 = _8 == 0usize;
    if _7 {
        return true;
    }
    _15 = _1.f1;
    _13 = _1.f0;
    _11 = T0_RefSlice { f0: _13, f1: _15 };
    _15 = _0.f1;
    _13 = _0.f0;
    _10 = T77_MutSlice { f0: _13, f1: _15 };
    _12 = f269_copy_from(_10, _11);
    _2 = true;
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::extend_from_slice::closure-1::FnOnce::call_once<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::clone::impl-Clone-for-T<u8>>`
pub unsafe fn f232_call_once(mut _0: T59_closure_1, mut _1: T92_generated_f8fa5e1c5000811a) -> T12_Vec {
    let mut _2: *mut u8;
    let mut _3: T12_Vec;
    let mut _4: T12_Vec;
    let mut _5: T12_Vec;
    let mut _6: T0_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T59_closure_1>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T59_closure_1>().write(_0);
        _3 = _1.f0;
        _5 = _3;
        _9 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _7 = rt::non_null(_2.cast::<*mut u8>().read());
        _6 = T0_RefSlice { f0: _7, f1: _9 };
        _4 = f270_with_clones(_5, _6);
        return _4;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::make_room<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f233_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
        _7 = f271_larger_capacity(_3, _4, _2, _8);
        _10 = rt::non_null(_0.cast::<*mut u8>().read());
        _9 = f96_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `alloc::vec::clone_at<u8, impl core::clone::impl-Clone-for-T<u8>>`
#[inline]
pub unsafe fn f234_clone_at(mut _0: T0_RefSlice, mut _1: usize) -> u8 {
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
    _2 = f272_clone(_3);
    return _2;
}

/// `core::slice::loading::store_u16`
#[inline(always)]
pub unsafe fn f235_store_u16(mut _0: *mut u8, mut _1: u16) -> u16 {
    let mut _2: u16;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: [u8; 2];
    _3 = _0;
    _3.cast::<u16>().write_unaligned(_1);
    _4 = ();
    _5 = [1u8, 0u8];
    _2 = rt::transmute::<[u8; 2], u16>(_5);
    return _2;
}

/// `core::num::bits::impl-u16::scatter`
#[inline(never)]
#[cold]
pub unsafe fn f236_scatter(mut _0: u16) -> [u8; 2] {
    let mut _1: [u8; 2];
    let mut _2: u8;
    let mut _3: u8;
    let mut _4: u16;
    _2 = _0 as u8;
    _4 = rt::Int::shr(_0, 8i32 as u64);
    _3 = _4 as u8;
    _1 = [_2, _3];
    return _1;
}

/// `core::ops::impl-Drop-for-T::drop<core::num::TryFromIntError>`
#[inline]
pub unsafe fn f237_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::alloc::max_count<u8>`
#[inline]
pub unsafe fn f238_max_count() -> usize {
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

/// `alloc::alloc::LEDGER`
pub static S9_LEDGER: rt::Static<T99_Ledger> = rt::Static::new(unsafe { T99_Ledger { f0: 0u8 } });

/// `alloc::alloc::take`
#[inline]
pub unsafe fn f239_take(mut _0: usize, mut _1: usize) -> T89_Result {
    let mut _2: T89_Result;
    let mut _3: bool;
    let mut _4: T89_Result;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _3 = _0 == 0usize;
    if _3 {
        _6 = core::ptr::without_provenance_mut::<u8>(0usize);
        _5 = _6.with_addr(_1);
        _4 = T89_Result::v0(_5);
        return _4;
    }
    _2 = f273_extern_allocate(_0, _1);
    return _2;
}

/// `kodecs_rtmp_wire::sha256::compress`
pub unsafe fn f240_compress(mut _0: [u32; 8], mut _1: *mut u8) -> [u32; 8] {
    let mut _2: *mut u8;
    let mut _3: [u32; 8];
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: u32;
    let mut _7: u32;
    let mut _8: u32;
    let mut _9: u32;
    let mut _10: u32;
    let mut _11: u32;
    let mut _12: u32;
    let mut _13: u32;
    let mut _14: usize;
    let mut _15: [u32; 64];
    let mut _16: bool;
    let mut _17: u32;
    let mut _18: [u8; 4];
    let mut _19: u8;
    let mut _20: usize;
    let mut _21: u8;
    let mut _22: usize;
    let mut _23: usize;
    let mut _24: u8;
    let mut _25: usize;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: usize;
    let mut _30: u8;
    let mut _31: bool;
    let mut _32: u32;
    let mut _33: u32;
    let mut _34: u32;
    let mut _35: u32;
    let mut _36: T100_generated_5515cc7a453fbe40;
    let mut _37: u32;
    let mut _38: usize;
    let mut _39: usize;
    let mut _40: u32;
    let mut _41: u32;
    let mut _42: u32;
    let mut _43: u32;
    let mut _44: u32;
    let mut _45: u32;
    let mut _46: u32;
    let mut _47: u32;
    let mut _48: u32;
    let mut _49: u32;
    let mut _50: u32;
    let mut _51: u32;
    let mut _52: u32;
    let mut _53: usize;
    let mut _54: usize;
    let mut _55: usize;
    let mut _56: u32;
    let mut _57: usize;
    let mut _58: usize;
    let mut _59: usize;
    let mut _60: usize;
    let mut _61: usize;
    let mut _62: usize;
    let mut _63: usize;
    let mut _64: usize;
    let mut _65: usize;
    let mut _66: usize;
    let mut _67: usize;
    let mut _68: usize;
    let mut _69: usize;
    let mut _70: usize;
    let mut _71: usize;
    let mut _72: usize;
    let mut _73: bool;
    let mut _74: u32;
    let mut _75: u32;
    let mut _76: u32;
    let mut _77: u32;
    let mut _78: u32;
    let mut _79: u32;
    let mut _80: u32;
    let mut _81: u32;
    let mut _82: u32;
    let mut _83: u32;
    let mut _84: u32;
    let mut _85: u32;
    let mut _86: u32;
    let mut _87: u32;
    let mut _88: u32;
    let mut _89: u32;
    let mut _90: *mut u8;
    let mut _91: usize;
    let mut _92: usize;
    let mut _93: u32;
    let mut _94: u32;
    let mut _95: u32;
    let mut _96: u32;
    let mut _97: u32;
    let mut _98: u32;
    let mut _99: u32;
    let mut _100: u32;
    let mut _101: u32;
    let mut _102: u32;
    let mut _103: u32;
    let mut _104: u32;
    let mut _105: u32;
    let mut _106: u32;
    let mut _107: u32;
    let mut _108: u32;
    let mut _109: u32;
    let mut _110: u32;
    let mut _111: u32;
    let mut _112: u32;
    let mut _113: usize;
    let mut _114: u32;
    let mut _115: u32;
    let mut _116: usize;
    let mut _117: u32;
    let mut _118: u32;
    let mut _119: usize;
    let mut _120: u32;
    let mut _121: u32;
    let mut _122: usize;
    let mut _123: u32;
    let mut _124: u32;
    let mut _125: usize;
    let mut _126: u32;
    let mut _127: u32;
    let mut _128: usize;
    let mut _129: u32;
    let mut _130: u32;
    let mut _131: usize;
    let mut _132: u32;
    let mut _133: u32;
    let mut _134: usize;
    let mut _141: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u32; 8]>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<[u32; 8]>().write(_0);
        {
            let mut storage = core::mem::MaybeUninit::<[u32; 64]>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _15 = [0u32; 64];
            _4.cast::<[u32; 64]>().write(_15);
            _5 = 0usize;
            'b0: {
                'l1: loop {
                    _16 = _5 < 16usize;
                    if _16 {
                        _20 = rt::Int::mul(4usize, _5);
                        _141 = _1.wrapping_add(_20);
                        _19 = _141.read();
                        _23 = rt::Int::mul(4usize, _5);
                        _22 = rt::Int::add(_23, 1usize);
                        _141 = _1.wrapping_add(_22);
                        _21 = _141.read();
                        _26 = rt::Int::mul(4usize, _5);
                        _25 = rt::Int::add(_26, 2usize);
                        _141 = _1.wrapping_add(_25);
                        _24 = _141.read();
                        _28 = rt::Int::mul(4usize, _5);
                        _27 = rt::Int::add(_28, 3usize);
                        _141 = _1.wrapping_add(_27);
                        _30 = _141.read();
                        _18 = [_19, _21, _24, _30];
                        _17 = f213_from_be_bytes(_18);
                        _29 = _5;
                        _141 = _4.cast::<u32>().wrapping_add(_29).cast::<u8>();
                        _141.cast::<u32>().write(_17);
                        _5 = rt::Int::add(_5, 1usize);
                    } else {
                        break 'b0;
                    }
                }
            }
            'b2: {
                'l3: loop {
                    _31 = _5 < 64usize;
                    if _31 {
                        _38 = rt::Int::sub(_5, 15usize);
                        _141 = _4.cast::<u32>().wrapping_add(_38).cast::<u8>();
                        _37 = _141.cast::<u32>().read();
                        _39 = rt::Int::sub(_5, 2usize);
                        _141 = _4.cast::<u32>().wrapping_add(_39).cast::<u8>();
                        _40 = _141.cast::<u32>().read();
                        _36 = T100_generated_5515cc7a453fbe40 { f0: _37, f1: _40 };
                        _32 = _36.f0;
                        _33 = _36.f1;
                        _42 = f83_rotate_right(_32, 7u32);
                        _43 = f83_rotate_right(_32, 18u32);
                        _41 = _42 ^ _43;
                        _44 = rt::Int::shr(_32, 3i32 as u64);
                        _34 = _41 ^ _44;
                        _46 = f83_rotate_right(_33, 17u32);
                        _47 = f83_rotate_right(_33, 19u32);
                        _45 = _46 ^ _47;
                        _48 = rt::Int::shr(_33, 10i32 as u64);
                        _35 = _45 ^ _48;
                        _53 = rt::Int::sub(_5, 16usize);
                        _141 = _4.cast::<u32>().wrapping_add(_53).cast::<u8>();
                        _52 = _141.cast::<u32>().read();
                        _51 = f84_wrapping_add(_52, _34);
                        _54 = rt::Int::sub(_5, 7usize);
                        _141 = _4.cast::<u32>().wrapping_add(_54).cast::<u8>();
                        _56 = _141.cast::<u32>().read();
                        _50 = f84_wrapping_add(_51, _56);
                        _49 = f84_wrapping_add(_50, _35);
                        _55 = _5;
                        _141 = _4.cast::<u32>().wrapping_add(_55).cast::<u8>();
                        _141.cast::<u32>().write(_49);
                        _5 = rt::Int::add(_5, 1usize);
                    } else {
                        break 'b2;
                    }
                }
            }
            _57 = 0usize;
            _58 = 1usize;
            _59 = 2usize;
            _60 = 3usize;
            _61 = 4usize;
            _62 = 5usize;
            _63 = 6usize;
            _64 = 7usize;
            _65 = 0usize;
            _141 = _2.cast::<u32>().wrapping_add(_65).cast::<u8>();
            _6 = _141.cast::<u32>().read();
            _66 = 1usize;
            _141 = _2.cast::<u32>().wrapping_add(_66).cast::<u8>();
            _7 = _141.cast::<u32>().read();
            _67 = 2usize;
            _141 = _2.cast::<u32>().wrapping_add(_67).cast::<u8>();
            _8 = _141.cast::<u32>().read();
            _68 = 3usize;
            _141 = _2.cast::<u32>().wrapping_add(_68).cast::<u8>();
            _9 = _141.cast::<u32>().read();
            _69 = 4usize;
            _141 = _2.cast::<u32>().wrapping_add(_69).cast::<u8>();
            _10 = _141.cast::<u32>().read();
            _70 = 5usize;
            _141 = _2.cast::<u32>().wrapping_add(_70).cast::<u8>();
            _11 = _141.cast::<u32>().read();
            _71 = 6usize;
            _141 = _2.cast::<u32>().wrapping_add(_71).cast::<u8>();
            _12 = _141.cast::<u32>().read();
            _72 = 7usize;
            _141 = _2.cast::<u32>().wrapping_add(_72).cast::<u8>();
            _13 = _141.cast::<u32>().read();
            _14 = 0usize;
            'b4: {
                'l5: loop {
                    _73 = _14 < 64usize;
                    if _73 {
                        _81 = f83_rotate_right(_10, 6u32);
                        _82 = f83_rotate_right(_10, 11u32);
                        _80 = _81 ^ _82;
                        _83 = f83_rotate_right(_10, 25u32);
                        _74 = _80 ^ _83;
                        _84 = _10 & _11;
                        _86 = !_10;
                        _85 = _86 & _12;
                        _75 = _84 ^ _85;
                        _89 = f84_wrapping_add(_13, _74);
                        _88 = f84_wrapping_add(_89, _75);
                        _90 = S16_constant_value.get();
                        _91 = _14;
                        _141 = _90.cast::<u32>().wrapping_add(_91).cast::<u8>();
                        _93 = _141.cast::<u32>().read();
                        _87 = f84_wrapping_add(_88, _93);
                        _92 = _14;
                        _141 = _4.cast::<u32>().wrapping_add(_92).cast::<u8>();
                        _94 = _141.cast::<u32>().read();
                        _76 = f84_wrapping_add(_87, _94);
                        _96 = f83_rotate_right(_6, 2u32);
                        _97 = f83_rotate_right(_6, 13u32);
                        _95 = _96 ^ _97;
                        _98 = f83_rotate_right(_6, 22u32);
                        _77 = _95 ^ _98;
                        _100 = _6 & _7;
                        _101 = _6 & _8;
                        _99 = _100 ^ _101;
                        _102 = _7 & _8;
                        _78 = _99 ^ _102;
                        _79 = f84_wrapping_add(_77, _78);
                        _103 = _12;
                        _13 = _103;
                        _104 = _11;
                        _12 = _104;
                        _105 = _10;
                        _11 = _105;
                        _106 = f84_wrapping_add(_9, _76);
                        _10 = _106;
                        _107 = _8;
                        _9 = _107;
                        _108 = _7;
                        _8 = _108;
                        _109 = _6;
                        _7 = _109;
                        _110 = f84_wrapping_add(_76, _79);
                        _6 = _110;
                        _14 = rt::Int::add(_14, 1usize);
                    } else {
                        break 'b4;
                    }
                }
            }
            _113 = 0usize;
            _141 = _2.cast::<u32>().wrapping_add(_113).cast::<u8>();
            _112 = _141.cast::<u32>().read();
            _111 = f84_wrapping_add(_112, _6);
            _116 = 1usize;
            _141 = _2.cast::<u32>().wrapping_add(_116).cast::<u8>();
            _115 = _141.cast::<u32>().read();
            _114 = f84_wrapping_add(_115, _7);
            _119 = 2usize;
            _141 = _2.cast::<u32>().wrapping_add(_119).cast::<u8>();
            _118 = _141.cast::<u32>().read();
            _117 = f84_wrapping_add(_118, _8);
            _122 = 3usize;
            _141 = _2.cast::<u32>().wrapping_add(_122).cast::<u8>();
            _121 = _141.cast::<u32>().read();
            _120 = f84_wrapping_add(_121, _9);
            _125 = 4usize;
            _141 = _2.cast::<u32>().wrapping_add(_125).cast::<u8>();
            _124 = _141.cast::<u32>().read();
            _123 = f84_wrapping_add(_124, _10);
            _128 = 5usize;
            _141 = _2.cast::<u32>().wrapping_add(_128).cast::<u8>();
            _127 = _141.cast::<u32>().read();
            _126 = f84_wrapping_add(_127, _11);
            _131 = 6usize;
            _141 = _2.cast::<u32>().wrapping_add(_131).cast::<u8>();
            _130 = _141.cast::<u32>().read();
            _129 = f84_wrapping_add(_130, _12);
            _134 = 7usize;
            _141 = _2.cast::<u32>().wrapping_add(_134).cast::<u8>();
            _133 = _141.cast::<u32>().read();
            _132 = f84_wrapping_add(_133, _13);
            _3 = [_111, _114, _117, _120, _123, _126, _129, _132];
        }
        return _3;
    }
    rt::unreachable()
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_add`
#[inline]
pub unsafe fn f241_wrapping_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `core::array::iter::impl-IntoIterator-for-a-T-N::into_iter<u8, 8>`
pub unsafe fn f242_into_iter(mut _0: *mut u8) -> T73_Iter {
    let mut _1: T73_Iter;
    let mut _2: T0_RefSlice;
    let mut _3: *mut u8;
    let mut _6: usize;
    _3 = _0;
    _6 = 8usize;
    _2 = T0_RefSlice { f0: _3, f1: _6 };
    _1 = f216_iter(_2);
    return _1;
}

/// `core::panicking::bytes_of`
pub unsafe fn f243_bytes_of(mut _0: *mut u8) -> [u8; 256] {
    let mut _1: [u8; 256];
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T101_generated_2ddfb47c19085556;
    let mut _6: [u8; 256];
    let mut _7: [u8; 256];
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: T91_MutSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T0_RefSlice;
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
        _5 = T101_generated_2ddfb47c19085556 { f0: _6, f1: 0usize, f2: 0usize };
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
                        _10 = T91_MutSlice { f0: _11, f1: _23 };
                        _13 = _3;
                        _18 = _4;
                        _27 = _0.cast::<u64>().wrapping_add(_18).cast::<u8>();
                        _19 = _27.cast::<u64>().read();
                        _20 = f99_to_le_bytes(_19);
                        _17.cast::<[u8; 8]>().write(_20);
                        _16 = _17;
                        _15 = _16;
                        _23 = 8usize;
                        _14 = T0_RefSlice { f0: _15, f1: _23 };
                        _9 = f244_append(_10, _13, _14);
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
pub unsafe fn f244_append(mut _0: T91_MutSlice, mut _1: usize, mut _2: T0_RefSlice) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T0_RefSlice;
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
                    _8 = f52_len(_2);
                    _5 = _7 < _8;
                    if _5 {
                    } else {
                        break 'b3;
                    }
                    _9 = _1;
                    _17 = _0.f1;
                    _15 = _0.f0;
                    _11 = T0_RefSlice { f0: _15, f1: _17 };
                    _10 = f52_len(_11);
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
pub unsafe fn f245_append_number(mut _0: T91_MutSlice, mut _1: usize, mut _2: u64) -> usize {
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: T0_RefSlice;
    let mut _7: T102_generated_5515cc7a453fbe40;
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
    let mut _20: T91_MutSlice;
    let mut _21: T0_RefSlice;
    let mut _22: *mut u8;
    let mut _23: T0_RefSlice;
    let mut _24: usize;
    let mut _25: T49_generated_5515cc7a453fbe40;
    let mut _26: *mut u8;
    let mut _28: usize;
    let mut _32: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 11]>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _8 = [58u8; 11];
        _7 = T102_generated_5515cc7a453fbe40 { f0: _8, f1: 11usize };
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
        _6 = T0_RefSlice { f0: _17, f1: _28 };
        {
            let mut storage = core::mem::MaybeUninit::<T49_generated_5515cc7a453fbe40>::uninit();
            _22 = (&raw mut storage).cast::<u8>();
            _23 = _6;
            _24 = rt::Int::sub(_5, 1usize);
            _25 = f74_split_at(_23, _24);
            _22.cast::<T49_generated_5515cc7a453fbe40>().write(_25);
            _28 = _22.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
            _26 = rt::non_null(_22.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
            _21 = T0_RefSlice { f0: _26, f1: _28 };
            _28 = _0.f1;
            _26 = _0.f0;
            _20 = T91_MutSlice { f0: _26, f1: _28 };
            _3 = f244_append(_20, _1, _21);
        }
    }
    return _3;
}

/// `core::panicking::abort_at::string-0`
pub static S10_string_0: rt::Static<[u8; 8]> = rt::Static::new(unsafe { *b"panicked" });

/// `core::panicking::abort_at::string-1`
pub static S11_string_1: rt::Static<[u8; 2]> = rt::Static::new(unsafe { *b": " });

/// `core::panicking::abort_at::string-2`
pub static S12_string_2: rt::Static<[u8; 4]> = rt::Static::new(unsafe { *b" at " });

/// `core::panicking::abort_at::string-3`
pub static S13_string_3: rt::Static<[u8; 2]> = rt::Static::new(unsafe { *b":\n" });

/// `core::panicking::abort_at::string-4`
pub static S14_string_4: rt::Static<[u8; 1]> = rt::Static::new(unsafe { *b"\n" });

/// `core::panicking::report`
pub unsafe fn f246_report(mut _0: T0_RefSlice) -> T68_generated_7f443bcd057b90f4 {
    let mut _1: T68_generated_7f443bcd057b90f4;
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
pub unsafe fn f247_abort() -> T68_generated_7f443bcd057b90f4 {
    let mut _0: T68_generated_7f443bcd057b90f4;
    rt::abort();
    return _0;
}

/// `alloc::alloc::impl-Allocator-for-Global::allocate`
#[inline]
pub unsafe fn f248_allocate(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T89_Result {
    let mut _3: T89_Result;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    _5 = S9_LEDGER.get();
    _4 = _5;
    _3 = f239_take(_1, _2);
    return _3;
}

/// `core::ptr::copy_nonoverlapping<u8>`
#[inline]
pub unsafe fn f249_copy_nonoverlapping(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: ();
    _4 = size_of::<u8>();
    _3 = rt::Int::mul(_2, _4);
    _5 = core::ptr::copy_nonoverlapping::<u8>(_0, _1, _3);
    return ();
}

/// `alloc::alloc::give_back`
#[inline]
pub unsafe fn f250_give_back(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: bool;
    let mut _4: ();
    _3 = _1 == 0usize;
    if _3 {
        return ();
    }
    _4 = f274_extern_deallocate(_0, _1, _2);
    return ();
}

/// `kodecs_rtmp_wire::chunk::impl-Reader-a::byte`
pub unsafe fn f251_byte(mut _0: *mut u8) -> T94_Option {
    let mut _1: T94_Option;
    let mut _2: *mut u8;
    let mut _3: T0_RefSlice;
    let mut _4: T103_generated_5515cc7a453fbe40;
    let mut _5: T104_Option;
    let mut _6: T0_RefSlice;
    let mut _7: T103_generated_5515cc7a453fbe40;
    let mut _8: T94_Option;
    let mut _9: T0_RefSlice;
    let mut _10: u8;
    let mut _11: *mut u8;
    let mut _13: usize;
    let mut _14: u32;
    _6 = _0.cast::<T0_RefSlice>().read();
    _5 = f275_split_first(_6);
    _14 = rt::Enum::variant_of(&_5);
    match _14 as u32 {
        1 => {
            _7 = rt::field::<_, T103_generated_5515cc7a453fbe40>(&_5, 1, 0);
            _4 = _7;
        }
        0 => {
            _8 = T94_Option::v0();
            return _8;
        }
        _ => {
            rt::unreachable();
        }
    }
    _2 = _4.f0;
    _3 = _4.f1;
    _13 = _3.f1;
    _11 = _3.f0;
    _9 = T0_RefSlice { f0: _11, f1: _13 };
    _0.cast::<T0_RefSlice>().write(_9);
    _10 = _2.read();
    _1 = T94_Option::v1(_10);
    return _1;
}

/// `kodecs_rtmp_wire::chunk::impl-Reader-a::fields`
pub unsafe fn f252_fields(mut _0: *mut u8, mut _1: u8, mut _2: bool, mut _3: *mut u8) -> T95_Option {
    let mut _4: T95_Option;
    let mut _5: bool;
    let mut _6: u32;
    let mut _7: T88_Option;
    let mut _8: *mut u8;
    let mut _9: u32;
    let mut _10: T95_Option;
    let mut _11: u32;
    let mut _12: bool;
    let mut _13: u32;
    let mut _14: u32;
    let mut _15: bool;
    let mut _16: u32;
    let mut _17: u32;
    let mut _18: u32;
    let mut _19: bool;
    let mut _20: u32;
    let mut _21: T88_Option;
    let mut _22: *mut u8;
    let mut _23: u32;
    let mut _24: T95_Option;
    let mut _25: u8;
    let mut _26: T94_Option;
    let mut _27: *mut u8;
    let mut _28: u8;
    let mut _29: T95_Option;
    let mut _30: bool;
    let mut _31: u32;
    let mut _32: [u8; 4];
    let mut _33: u8;
    let mut _34: T94_Option;
    let mut _35: *mut u8;
    let mut _36: u8;
    let mut _37: T94_Option;
    let mut _38: *mut u8;
    let mut _39: u8;
    let mut _40: T94_Option;
    let mut _41: *mut u8;
    let mut _42: u8;
    let mut _43: T94_Option;
    let mut _44: *mut u8;
    let mut _45: u8;
    let mut _46: T95_Option;
    let mut _47: u8;
    let mut _48: T95_Option;
    let mut _49: u8;
    let mut _50: T95_Option;
    let mut _51: u8;
    let mut _52: T95_Option;
    let mut _53: bool;
    let mut _54: u32;
    let mut _55: u64;
    let mut _56: u32;
    let mut _57: u64;
    let mut _58: u64;
    let mut _59: u32;
    let mut _60: T88_Option;
    let mut _61: *mut u8;
    let mut _62: u64;
    let mut _63: u8;
    let mut _64: T94_Option;
    let mut _65: *mut u8;
    let mut _66: u32;
    let mut _67: T95_Option;
    let mut _68: u8;
    let mut _69: T95_Option;
    let mut _70: bool;
    let mut _71: bool;
    let mut _72: u32;
    let mut _73: u32;
    let mut _74: u32;
    let mut _78: u32;
    _5 = _1 < 3u8;
    if _5 {
        _8 = _0;
        _7 = f276_three(_8);
        _78 = rt::Enum::variant_of(&_7);
        match _78 as u32 {
            1 => {
                _9 = rt::field::<_, u32>(&_7, 1, 4);
                _6 = _9;
            }
            0 => {
                _10 = T95_Option::v0();
                return _10;
            }
            _ => {
                rt::unreachable();
            }
        }
        _3.wrapping_add(4).cast::<u32>().write(_6);
        _12 = _1 == 0u8;
        if _12 {
            _11 = _3.wrapping_add(4).cast::<u32>().read();
        } else {
            _13 = _3.cast::<u32>().read();
            _14 = _3.wrapping_add(4).cast::<u32>().read();
            _11 = f84_wrapping_add(_13, _14);
        }
        _3.cast::<u32>().write(_11);
    } else {
        _15 = !_2;
        if _15 {
            _17 = _3.cast::<u32>().read();
            _18 = _3.wrapping_add(4).cast::<u32>().read();
            _16 = f84_wrapping_add(_17, _18);
            _3.cast::<u32>().write(_16);
        }
    }
    _19 = _1 < 2u8;
    if _19 {
        _22 = _0;
        _21 = f276_three(_22);
        _78 = rt::Enum::variant_of(&_21);
        match _78 as u32 {
            1 => {
                _23 = rt::field::<_, u32>(&_21, 1, 4);
                _20 = _23;
            }
            0 => {
                _24 = T95_Option::v0();
                return _24;
            }
            _ => {
                rt::unreachable();
            }
        }
        _3.wrapping_add(8).cast::<u32>().write(_20);
        _27 = _0;
        _26 = f251_byte(_27);
        _78 = rt::Enum::variant_of(&_26);
        match _78 as u32 {
            1 => {
                _28 = rt::field::<_, u8>(&_26, 1, 1);
                _25 = _28;
            }
            0 => {
                _29 = T95_Option::v0();
                return _29;
            }
            _ => {
                rt::unreachable();
            }
        }
        _3.wrapping_add(16).write(_25);
    }
    _30 = _1 < 1u8;
    if _30 {
        _35 = _0;
        _34 = f251_byte(_35);
        _78 = rt::Enum::variant_of(&_34);
        match _78 as u32 {
            1 => {
                _45 = rt::field::<_, u8>(&_34, 1, 1);
                _33 = _45;
            }
            0 => {
                _46 = T95_Option::v0();
                return _46;
            }
            _ => {
                rt::unreachable();
            }
        }
        _38 = _0;
        _37 = f251_byte(_38);
        _78 = rt::Enum::variant_of(&_37);
        match _78 as u32 {
            1 => {
                _47 = rt::field::<_, u8>(&_37, 1, 1);
                _36 = _47;
            }
            0 => {
                _48 = T95_Option::v0();
                return _48;
            }
            _ => {
                rt::unreachable();
            }
        }
        _41 = _0;
        _40 = f251_byte(_41);
        _78 = rt::Enum::variant_of(&_40);
        match _78 as u32 {
            1 => {
                _49 = rt::field::<_, u8>(&_40, 1, 1);
                _39 = _49;
            }
            0 => {
                _50 = T95_Option::v0();
                return _50;
            }
            _ => {
                rt::unreachable();
            }
        }
        _44 = _0;
        _43 = f251_byte(_44);
        _78 = rt::Enum::variant_of(&_43);
        match _78 as u32 {
            1 => {
                _51 = rt::field::<_, u8>(&_43, 1, 1);
                _42 = _51;
            }
            0 => {
                _52 = T95_Option::v0();
                return _52;
            }
            _ => {
                rt::unreachable();
            }
        }
        _32 = [_33, _36, _39, _42];
        _31 = f260_from_le_bytes(_32);
        _3.wrapping_add(12).cast::<u32>().write(_31);
    }
    _54 = _3.wrapping_add(4).cast::<u32>().read();
    _53 = _54 >= 16777215u32;
    if _53 {
        _61 = _0;
        _60 = f276_three(_61);
        _78 = rt::Enum::variant_of(&_60);
        match _78 as u32 {
            1 => {
                _66 = rt::field::<_, u32>(&_60, 1, 4);
                _59 = _66;
            }
            0 => {
                _67 = T95_Option::v0();
                return _67;
            }
            _ => {
                rt::unreachable();
            }
        }
        _58 = _59 as u64;
        _57 = rt::Int::mul(_58, 256u64);
        _65 = _0;
        _64 = f251_byte(_65);
        _78 = rt::Enum::variant_of(&_64);
        match _78 as u32 {
            1 => {
                _68 = rt::field::<_, u8>(&_64, 1, 1);
                _63 = _68;
            }
            0 => {
                _69 = T95_Option::v0();
                return _69;
            }
            _ => {
                rt::unreachable();
            }
        }
        _62 = _63 as u64;
        _55 = rt::Int::add(_57, _62);
        _56 = rt::exact!(_55, u64, u32);
        _70 = _1 == 0u8;
        if _70 {
            _3.cast::<u32>().write(_56);
        } else {
            _71 = !_2;
            if _71 {
                _73 = _3.cast::<u32>().read();
                _74 = f138_wrapping_sub(_56, 16777215u32);
                _72 = f84_wrapping_add(_73, _74);
                _3.cast::<u32>().write(_72);
            }
        }
    }
    _4 = T95_Option::v1(());
    return _4;
}

/// `core::option::impl-Option-T::is_some<()>`
#[inline]
pub unsafe fn f253_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T95_Option as rt::Enum>::variant(_0, true);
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

/// `alloc::vec::buffer::grow_to<kodecs_rtmp_wire::chunk::Stream, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f254_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T14_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T14_Global;
    _5 = size_of::<T44_Stream>();
    _6 = align_of::<T44_Stream>();
    {
        let mut storage = core::mem::MaybeUninit::<T14_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T14_Global>().read();
        _7.cast::<T14_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f164_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T14_Global>().read();
        _0.cast::<T14_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::impl-Vec-T-A::capacity<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f255_capacity(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-usize::saturating_mul`
#[inline]
pub unsafe fn f256_saturating_mul(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = _0.saturating_mul(_1);
    return _2;
}

/// `alloc::vec::growing::impl-Vec-T-A::reserve_exact<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f257_reserve_exact(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T105_Result;
    let mut _3: *mut u8;
    let mut _4: T68_generated_7f443bcd057b90f4;
    let mut _8: u32;
    'b0: {
        'b1: {
            _3 = _0;
            _2 = f277_try_reserve_exact(_3, _1);
            _8 = rt::Enum::variant_of(&_2);
            match _8 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _4 = f192_out_of_memory();
            rt::unreachable();
        }
    }
    return ();
}

/// `kodecs_rtmp_wire::chunk::Assembly::impl-Drop::drop`
#[inline]
pub unsafe fn f258_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(rt::pick(20, 24));
    _5 = f60_drop(_1);
    return ();
}

/// `core::option::impl-Option-T::is_none<core::str::RefStr>`
#[inline]
pub unsafe fn f259_is_none(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T96_Option as rt::Enum>::variant(_0, true);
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

/// `core::num::bits::impl-u32-3::from_le_bytes`
#[inline]
pub unsafe fn f260_from_le_bytes(mut _0: [u8; 4]) -> u32 {
    let mut _1: u32;
    let mut _2: u32;
    let mut _3: u16;
    let mut _4: T106_generated_5515cc7a453fbe40;
    let mut _5: bool;
    let mut _6: u32;
    _4 = f278_join_u32(_0);
    _2 = _4.f0;
    _3 = _4.f1;
    _5 = _3 == 1u16;
    if _5 {
        _6 = _2;
        return _6;
    }
    _1 = f279_gather(_0);
    return _1;
}

/// `core::str::utf8::automaton::ROWS::promoted-0`
pub static S15_promoted_0: rt::Static<[u64; 256]> = rt::Static::new(unsafe { [384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 384u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 5067374519672832u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79989776080896u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 79178027261952u64, 0u64, 0u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 768u64, 1920u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 1152u64, 2304u64, 1152u64, 1152u64, 2688u64, 1536u64, 1536u64, 1536u64, 3072u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64] });

/// `core::slice::ascii::runs::is_ascii_stride`
#[inline]
pub unsafe fn f261_is_ascii_stride(mut _0: T0_RefSlice, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: V107;
    let mut _4: V107;
    let mut _5: V108;
    let mut _6: V107;
    let mut _7: T0_RefSlice;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: V107;
    let mut _11: T0_RefSlice;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: V107;
    let mut _15: T0_RefSlice;
    let mut _16: usize;
    let mut _17: V107;
    let mut _18: T0_RefSlice;
    let mut _19: V107;
    let mut _20: V107;
    let mut _21: u64;
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _7 = T0_RefSlice { f0: _22, f1: _24 };
    _9 = rt::Int::mul(3usize, 32usize);
    _8 = rt::Int::sub(_1, _9);
    _6 = f280_read_lanes(_7, _8);
    _24 = _0.f1;
    _22 = _0.f0;
    _11 = T0_RefSlice { f0: _22, f1: _24 };
    _13 = rt::Int::mul(2usize, 32usize);
    _12 = rt::Int::sub(_1, _13);
    _10 = f280_read_lanes(_11, _12);
    _3 = V107(core::array::from_fn(|i| { _6.0[i] | _10.0[i] }));
    _24 = _0.f1;
    _22 = _0.f0;
    _15 = T0_RefSlice { f0: _22, f1: _24 };
    _16 = rt::Int::sub(_1, 32usize);
    _14 = f280_read_lanes(_15, _16);
    _24 = _0.f1;
    _22 = _0.f0;
    _18 = T0_RefSlice { f0: _22, f1: _24 };
    _17 = f280_read_lanes(_18, _1);
    _4 = V107(core::array::from_fn(|i| { _14.0[i] | _17.0[i] }));
    _19 = V107(core::array::from_fn(|i| { _3.0[i] | _4.0[i] }));
    _20 = V107(core::array::from_fn(|i| { 128u8 }));
    _5 = V108(core::array::from_fn(|i| { if { _19.0[i] >= _20.0[i] } { !(0 as i8) } else { 0 } }));
    _21 = rt::bitmask(_5.0, |it| it.leading_zeros() == 0);
    _2 = _21 == 0u64;
    return _2;
}

/// `core::str::utf8::is_continuation`
#[inline]
pub unsafe fn f262_is_continuation(mut _0: u8) -> bool {
    let mut _1: bool;
    let mut _2: u8;
    _2 = rt::Int::shr(_0, 6i32 as u64);
    _1 = _2 == 2u8;
    return _1;
}

/// `core::hash::fold::read_u64`
#[inline(always)]
pub unsafe fn f263_read_u64(mut _0: T0_RefSlice, mut _1: usize) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u16;
    let mut _5: T0_RefSlice;
    let mut _6: ();
    let mut _7: T109_generated_5515cc7a453fbe40;
    let mut _8: T0_RefSlice;
    let mut _9: bool;
    let mut _10: u64;
    let mut _11: T0_RefSlice;
    let mut _12: *mut u8;
    let mut _14: usize;
    _14 = _0.f1;
    _12 = _0.f0;
    _5 = T0_RefSlice { f0: _12, f1: _14 };
    _6 = f281_are_bytes(_5);
    _14 = _0.f1;
    _12 = _0.f0;
    _8 = T0_RefSlice { f0: _12, f1: _14 };
    _7 = f282_load_u64(_8, _1);
    _3 = _7.f0;
    _4 = _7.f1;
    _9 = _4 == 1u16;
    if _9 {
        _10 = _3;
        return _10;
    }
    _14 = _0.f1;
    _12 = _0.f0;
    _11 = T0_RefSlice { f0: _12, f1: _14 };
    _2 = f283_gather_u64(_11, _1);
    return _2;
}

/// `core::char::impl-char::from_u32_unchecked`
#[inline]
pub unsafe fn f264_from_u32_unchecked(mut _0: u32) -> u32 {
    let mut _1: u32;
    _1 = _0;
    return _1;
}

/// `core::cmp::scalars::impl-Runs-for-u8::are_equal`
#[inline(never)]
pub unsafe fn f265_are_equal(mut _0: T0_RefSlice, mut _1: T0_RefSlice) -> bool {
    let mut _2: bool;
    let mut _3: T0_RefSlice;
    let mut _4: T0_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _3 = T0_RefSlice { f0: _5, f1: _7 };
    _7 = _1.f1;
    _5 = _1.f0;
    _4 = T0_RefSlice { f0: _5, f1: _7 };
    _2 = f284_are_equal(_3, _4);
    return _2;
}

/// `core::slice::comparing::compare_starts`
#[inline]
pub unsafe fn f266_compare_starts(mut _0: T0_RefSlice, mut _1: T0_RefSlice, mut _2: usize) -> i8 {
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

/// `alloc::alloc::impl-Allocator-for-Global::reallocate`
#[inline]
pub unsafe fn f267_reallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize) -> T89_Result {
    let mut _5: T89_Result;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _7 = S9_LEDGER.get();
    _6 = _7;
    _5 = f285_resize(_1, _2, _3, _4);
    return _5;
}

/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<u8>>`
#[inline]
pub unsafe fn f268_len(mut _0: T98_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `core::slice::slots::copy_from<u8>`
#[inline]
pub unsafe fn f269_copy_from(mut _0: T77_MutSlice, mut _1: T0_RefSlice) -> () {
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
pub unsafe fn f270_with_clones(mut _0: T12_Vec, mut _1: T0_RefSlice) -> T12_Vec {
    let mut _2: *mut u8;
    let mut _3: T12_Vec;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: T12_Vec;
    let mut _9: T110_Vec;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: ();
    let mut _14: bool;
    let mut _15: *mut u8;
    let mut _16: T77_MutSlice;
    let mut _17: *mut u8;
    let mut _18: T77_MutSlice;
    let mut _20: T77_MutSlice;
    let mut _21: T0_RefSlice;
    let mut _22: T112_generated_5515cc7a453fbe40;
    let mut _23: T12_Vec;
    let mut _24: T110_Vec;
    let mut _25: T110_Vec;
    let mut _26: T12_Vec;
    let mut _28: *mut u8;
    let mut _29: T0_RefSlice;
    let mut _30: ();
    let mut _31: *mut u8;
    let mut _33: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T12_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T12_Vec>().write(_0);
        {
            let mut storage = core::mem::MaybeUninit::<T110_Vec>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T12_Vec>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _7 = _2;
                _4 = f57_len(_7);
                _8 = _2.cast::<T12_Vec>().read();
                _9 = f286_into_slots(_8);
                _5.cast::<T110_Vec>().write(_9);
                _12 = f52_len(_1);
                _11 = _5;
                _13 = f287_add_slots(_11, _12);
                {
                    let mut storage = core::mem::MaybeUninit::<T112_generated_5515cc7a453fbe40>::uninit();
                    _15 = (&raw mut storage).cast::<u8>();
                    _17 = _5;
                    _16 = f288_deref_mut(_17);
                    _33 = _16.f1;
                    _31 = _16.f0;
                    _18 = T77_MutSlice { f0: _31, f1: _33 };
                    _22 = f289_split_at_mut(_18, _4);
                    _15.cast::<T112_generated_5515cc7a453fbe40>().write(_22);
                    _33 = _1.f1;
                    _31 = _1.f0;
                    _21 = T0_RefSlice { f0: _31, f1: _33 };
                    _33 = _15.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
                    _31 = rt::non_null(_15.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
                    _20 = T77_MutSlice { f0: _31, f1: _33 };
                    _14 = f290_clone_in_bulk(_20, _21);
                }
                if _14 {
                    _24 = _5.cast::<T110_Vec>().read();
                    _23 = f291_into_values(_24);
                    return _23;
                }
                _25 = _5.cast::<T110_Vec>().read();
                _26 = f292_first_values(_25, _4);
                _6.cast::<T12_Vec>().write(_26);
                _33 = _1.f1;
                _31 = _1.f0;
                _29 = T0_RefSlice { f0: _31, f1: _33 };
                _28 = _6;
                _30 = f102_append_clones(_28, _29);
                _3 = _6.cast::<T12_Vec>().read();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::larger_capacity`
pub unsafe fn f271_larger_capacity(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T46_Option;
    let mut _7: T68_generated_7f443bcd057b90f4;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _14: u32;
    'b0: {
        'b1: {
            _6 = f293_checked_add(_0, _2);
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
        _7 = f192_out_of_memory();
        rt::unreachable();
    }
    _9 = f294_saturating_add(_1, _1);
    _8 = f163_max(_5, _9);
    _10 = f162_least_capacity(_3);
    _4 = f163_max(_8, _10);
    return _4;
}

/// `core::clone::impl-Clone-for-T::clone<u8>`
#[inline]
pub unsafe fn f272_clone(mut _0: *mut u8) -> u8 {
    let mut _1: u8;
    _1 = _0.read();
    return _1;
}

/// `global::extern-allocate`
#[inline(always)]
pub unsafe fn f273_extern_allocate(a: usize, b: usize, ) -> T89_Result {
    let block = rt::allocate(a, b, false);
    if block.is_null() { T89_Result::v1(rt::zeroed()) } else { T89_Result::v0(block) }
}

/// `kodecs_rtmp_wire::sha256::K::constant-value`
pub static S16_constant_value: rt::Static<[u32; 64]> = rt::Static::new(unsafe { [1116352408u32, 1899447441u32, 3049323471u32, 3921009573u32, 961987163u32, 1508970993u32, 2453635748u32, 2870763221u32, 3624381080u32, 310598401u32, 607225278u32, 1426881987u32, 1925078388u32, 2162078206u32, 2614888103u32, 3248222580u32, 3835390401u32, 4022224774u32, 264347078u32, 604807628u32, 770255983u32, 1249150122u32, 1555081692u32, 1996064986u32, 2554220882u32, 2821834349u32, 2952996808u32, 3210313671u32, 3336571891u32, 3584528711u32, 113926993u32, 338241895u32, 666307205u32, 773529912u32, 1294757372u32, 1396182291u32, 1695183700u32, 1986661051u32, 2177026350u32, 2456956037u32, 2730485921u32, 2820302411u32, 3259730800u32, 3345764771u32, 3516065817u32, 3600352804u32, 4094571909u32, 275423344u32, 430227734u32, 506948616u32, 659060556u32, 883997877u32, 958139571u32, 1322822218u32, 1537002063u32, 1747873779u32, 1955562222u32, 2024104815u32, 2227730452u32, 2361852424u32, 2428436474u32, 2756734187u32, 3204031479u32, 3329325298u32] });

/// `global::extern-deallocate`
#[inline(always)]
pub unsafe fn f274_extern_deallocate(a: *mut u8, b: usize, c: usize) {
    rt::deallocate(a, b, c)
}

/// `core::slice::ends::impl-RefSlice-a-T::split_first<u8>`
pub unsafe fn f275_split_first(mut _0: T0_RefSlice) -> T104_Option {
    let mut _1: T104_Option;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T104_Option;
    let mut _5: T103_generated_5515cc7a453fbe40;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: T0_RefSlice;
    let mut _9: *mut u8;
    let mut _10: T49_generated_5515cc7a453fbe40;
    let mut _11: *mut u8;
    let mut _13: usize;
    let mut _17: *mut u8;
    _3 = f52_len(_0);
    _2 = _3 == 0usize;
    if _2 {
        _4 = T104_Option::v0();
        return _4;
    }
    {
        let mut storage = core::mem::MaybeUninit::<T49_generated_5515cc7a453fbe40>::uninit();
        _9 = (&raw mut storage).cast::<u8>();
        _7 = 0usize;
        _13 = _0.f1;
        _11 = _0.f0;
        _13 = rt::Int::sub(_13, _7);
        _13 = rt::Int::sub(_13, 1usize);
        _17 = _11.wrapping_add(_7);
        _6 = _17;
        _10 = f74_split_at(_0, 1usize);
        _9.cast::<T49_generated_5515cc7a453fbe40>().write(_10);
        _13 = _9.wrapping_add(rt::pick(12, 24)).cast::<usize>().read();
        _11 = rt::non_null(_9.wrapping_add(rt::pick(8, 16)).cast::<*mut u8>().read());
        _8 = T0_RefSlice { f0: _11, f1: _13 };
        _5 = T103_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
        _1 = T104_Option::v1(_5);
    }
    return _1;
}

/// `kodecs_rtmp_wire::chunk::impl-Reader-a::three`
pub unsafe fn f276_three(mut _0: *mut u8) -> T88_Option {
    let mut _1: T88_Option;
    let mut _2: u32;
    let mut _3: u32;
    let mut _4: u32;
    let mut _5: u32;
    let mut _6: u8;
    let mut _7: T94_Option;
    let mut _8: *mut u8;
    let mut _9: u32;
    let mut _10: u32;
    let mut _11: u8;
    let mut _12: T94_Option;
    let mut _13: *mut u8;
    let mut _14: u32;
    let mut _15: u8;
    let mut _16: T94_Option;
    let mut _17: *mut u8;
    let mut _18: u8;
    let mut _19: T88_Option;
    let mut _20: u8;
    let mut _21: T88_Option;
    let mut _22: u8;
    let mut _23: T88_Option;
    let mut _27: u32;
    _8 = _0;
    _7 = f251_byte(_8);
    _27 = rt::Enum::variant_of(&_7);
    match _27 as u32 {
        1 => {
            _18 = rt::field::<_, u8>(&_7, 1, 1);
            _6 = _18;
        }
        0 => {
            _19 = T88_Option::v0();
            return _19;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5 = _6 as u32;
    _4 = rt::Int::mul(_5, 65536u32);
    _13 = _0;
    _12 = f251_byte(_13);
    _27 = rt::Enum::variant_of(&_12);
    match _27 as u32 {
        1 => {
            _20 = rt::field::<_, u8>(&_12, 1, 1);
            _11 = _20;
        }
        0 => {
            _21 = T88_Option::v0();
            return _21;
        }
        _ => {
            rt::unreachable();
        }
    }
    _10 = _11 as u32;
    _9 = rt::Int::mul(_10, 256u32);
    _3 = rt::Int::add(_4, _9);
    _17 = _0;
    _16 = f251_byte(_17);
    _27 = rt::Enum::variant_of(&_16);
    match _27 as u32 {
        1 => {
            _22 = rt::field::<_, u8>(&_16, 1, 1);
            _15 = _22;
        }
        0 => {
            _23 = T88_Option::v0();
            return _23;
        }
        _ => {
            rt::unreachable();
        }
    }
    _14 = _15 as u32;
    _2 = rt::Int::add(_3, _14);
    _1 = T88_Option::v1(_2);
    return _1;
}

/// `alloc::vec::growing::impl-Vec-T-A::try_reserve_exact<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f277_try_reserve_exact(mut _0: *mut u8, mut _1: usize) -> T105_Result {
    let mut _2: T105_Result;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: T105_Result;
    let mut _11: T46_Option;
    let mut _12: T105_Result;
    let mut _13: T81_AllocError;
    let mut _14: *mut u8;
    let mut _18: u32;
    _5 = _0;
    _3 = f57_len(_5);
    _9 = _0;
    _8 = f255_capacity(_9);
    _7 = rt::Int::sub(_8, _3);
    _6 = _1 <= _7;
    if _6 {
        _10 = T105_Result::v0(());
        return _10;
    }
    'b0: {
        'b1: {
            _11 = f293_checked_add(_3, _1);
            _18 = rt::Enum::variant_of(&_11);
            match _18 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _4 = rt::field::<_, usize>(&_11, 1, rt::pick(4, 8));
            break 'b0;
        }
        _13 = T81_AllocError {  };
        _12 = T105_Result::v1(_13);
        return _12;
    }
    _14 = _0;
    _2 = f295_set_capacity(_14, _4);
    return _2;
}

/// `core::slice::loading::join_u32`
#[inline(always)]
pub unsafe fn f278_join_u32(mut _0: [u8; 4]) -> T106_generated_5515cc7a453fbe40 {
    let mut _1: T106_generated_5515cc7a453fbe40;
    let mut _2: u32;
    let mut _3: u16;
    let mut _4: [u8; 2];
    _2 = rt::transmute::<[u8; 4], u32>(_0);
    _4 = [1u8, 0u8];
    _3 = rt::transmute::<[u8; 2], u16>(_4);
    _1 = T106_generated_5515cc7a453fbe40 { f0: _2, f1: _3 };
    return _1;
}

/// `core::num::bits::impl-u32-3::gather`
#[inline(never)]
#[cold]
pub unsafe fn f279_gather(mut _0: [u8; 4]) -> u32 {
    let mut _1: *mut u8;
    let mut _2: u32;
    let mut _3: u8;
    let mut _4: u8;
    let mut _5: u8;
    let mut _6: u8;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: u64;
    let mut _18: u64;
    let mut _19: u64;
    let mut _20: u64;
    let mut _21: u64;
    let mut _22: u64;
    let mut _23: u64;
    let mut _24: u64;
    let mut _25: u64;
    let mut _32: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 4]>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<[u8; 4]>().write(_0);
        _7 = 0usize;
        _8 = 1usize;
        _9 = 2usize;
        _10 = 3usize;
        _11 = 0usize;
        _32 = _1.wrapping_add(_11);
        _3 = _32.read();
        _12 = 1usize;
        _32 = _1.wrapping_add(_12);
        _4 = _32.read();
        _13 = 2usize;
        _32 = _1.wrapping_add(_13);
        _5 = _32.read();
        _14 = 3usize;
        _32 = _1.wrapping_add(_14);
        _6 = _32.read();
        _19 = _3 as u64;
        _18 = rt::Int::shl(_19, 0i32 as u64);
        _21 = _4 as u64;
        _20 = rt::Int::shl(_21, 8i32 as u64);
        _17 = _18 | _20;
        _23 = _5 as u64;
        _22 = rt::Int::shl(_23, 16i32 as u64);
        _16 = _17 | _22;
        _25 = _6 as u64;
        _24 = rt::Int::shl(_25, 24i32 as u64);
        _15 = _16 | _24;
        _2 = _15 as u32;
        return _2;
    }
    rt::unreachable()
}

/// `core::slice::words::read_lanes<32>`
#[inline]
pub unsafe fn f280_read_lanes(mut _0: T0_RefSlice, mut _1: usize) -> V107 {
    let mut _2: V107;
    let mut _3: [u8; 32];
    let mut _4: T0_RefSlice;
    let mut _5: T0_RefSlice;
    let mut _6: T0_RefSlice;
    let mut _7: T66_Range;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    _12 = _0.f1;
    _10 = _0.f0;
    _6 = T0_RefSlice { f0: _10, f1: _12 };
    _9 = 32usize;
    _8 = rt::Int::sub(_1, _9);
    _7 = T66_Range { f0: _8, f1: _1 };
    _5 = f117_index(_7, _6);
    _12 = _5.f1;
    _10 = _5.f0;
    _4 = T0_RefSlice { f0: _10, f1: _12 };
    _3 = f296_read_array(_4);
    _2 = V107(_3);
    return _2;
}

/// `core::slice::views::are_bytes`
#[inline]
pub unsafe fn f281_are_bytes(mut _0: T0_RefSlice) -> () {
    return ();
}

/// `core::slice::loading::load_u64`
#[inline(always)]
pub unsafe fn f282_load_u64(mut _0: T0_RefSlice, mut _1: usize) -> T109_generated_5515cc7a453fbe40 {
    let mut _2: T109_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: u64;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: u16;
    let mut _12: [u8; 2];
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
    _2 = T109_generated_5515cc7a453fbe40 { f0: _5, f1: _11 };
    return _2;
}

/// `core::hash::fold::gather_u64`
#[inline(never)]
#[cold]
pub unsafe fn f283_gather_u64(mut _0: T0_RefSlice, mut _1: usize) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: usize;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: usize;
    let mut _14: u64;
    let mut _15: u64;
    let mut _16: usize;
    let mut _17: u64;
    let mut _18: u64;
    let mut _19: usize;
    let mut _20: u64;
    let mut _21: u64;
    let mut _22: usize;
    let mut _23: u64;
    let mut _24: u64;
    let mut _25: usize;
    let mut _26: u64;
    let mut _27: u64;
    let mut _28: usize;
    let mut _29: u64;
    let mut _30: u64;
    let mut _31: usize;
    let mut _32: u8;
    let mut _33: u8;
    let mut _34: u8;
    let mut _35: u8;
    let mut _36: u8;
    let mut _37: u8;
    let mut _38: u8;
    let mut _39: u8;
    let mut _40: *mut u8;
    let mut _42: usize;
    let mut _46: *mut u8;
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

/// `core::cmp::blocks::are_equal<u8, impl core::cmp::scalars::impl-Scalar-for-u8>`
#[inline]
pub unsafe fn f284_are_equal(mut _0: T0_RefSlice, mut _1: T0_RefSlice) -> bool {
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T113_generated_5515cc7a453fbe40;
    let mut _7: bool;
    let mut _8: T0_RefSlice;
    let mut _9: T0_RefSlice;
    let mut _10: T0_RefSlice;
    let mut _11: T0_RefSlice;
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
    _8 = T0_RefSlice { f0: _19, f1: _21 };
    _21 = _1.f1;
    _19 = _1.f0;
    _9 = T0_RefSlice { f0: _19, f1: _21 };
    _7 = f297_start_alike(_8, _9);
    if _7 {
        _21 = _0.f1;
        _19 = _0.f0;
        _10 = T0_RefSlice { f0: _19, f1: _21 };
        _21 = _1.f1;
        _19 = _1.f0;
        _11 = T0_RefSlice { f0: _19, f1: _21 };
        _6 = f298_pass_equal(_10, _11, false);
    } else {
        _6 = T113_generated_5515cc7a453fbe40 { f0: 0usize, f1: false };
    }
    _3 = _6.f0;
    _4 = _6.f1;
    if _4 {
        return false;
    }
    _5 = f52_len(_0);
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
                _14 = f299_same(_15, _17);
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

/// `alloc::alloc::resize`
#[inline]
pub unsafe fn f285_resize(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T89_Result {
    let mut _4: T89_Result;
    let mut _5: bool;
    let mut _6: T89_Result;
    _5 = _1 == 0usize;
    if _5 {
        _6 = f239_take(_2, _3);
        return _6;
    }
    _4 = f300_extern_reallocate(_0, _1, _2, _3);
    return _4;
}

/// `alloc::vec::slots::impl-Vec-T-A::into_slots<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f286_into_slots(mut _0: T12_Vec) -> T110_Vec {
    let mut _1: *mut u8;
    let mut _2: T110_Vec;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T14_Global;
    let mut _7: T13_Header;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: T12_Vec;
    let mut _12: usize;
    let mut _13: T111_Header;
    let mut _14: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T12_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T12_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T13_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T14_Global>().read();
        _11 = _1.cast::<T12_Vec>().read();
        _10 = ();
        _12 = size_of::<T90_Slot>();
        _14 = _3;
        _13 = T111_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T110_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::add_slots<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f287_add_slots(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _2 = _3;
    _4 = _0.wrapping_add(rt::pick(12, 24));
    _5 = f301_make_room(_2, _4, _1);
    _6 = _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().read();
    _7 = rt::Int::add(_6, _1);
    _2.wrapping_add(rt::pick(8, 16)).cast::<usize>().write(_7);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f288_deref_mut(mut _0: *mut u8) -> T77_MutSlice {
    let mut _1: T77_MutSlice;
    let mut _2: T77_MutSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T77_MutSlice;
    let mut _6: T77_MutSlice;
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
    _6 = f302_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T77_MutSlice { f0: _10, f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T77_MutSlice { f0: _10, f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T77_MutSlice { f0: _10, f1: _12 };
    return _1;
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<u8>>`
#[inline]
pub unsafe fn f289_split_at_mut(mut _0: T77_MutSlice, mut _1: usize) -> T112_generated_5515cc7a453fbe40 {
    let mut _2: T112_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T77_MutSlice;
    let mut _7: T77_MutSlice;
    let mut _8: T77_MutSlice;
    let mut _9: T77_MutSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f303_element(_3, _1);
    _7 = T77_MutSlice { f0: _3, f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T77_MutSlice { f0: _12, f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T77_MutSlice { f0: _10, f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T77_MutSlice { f0: _12, f1: _14 };
    _2 = T112_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::clone_in_bulk<u8, impl core::clone::impl-Clone-for-T<u8>>`
#[inline]
pub unsafe fn f290_clone_in_bulk(mut _0: T77_MutSlice, mut _1: T0_RefSlice) -> bool {
    let mut _2: bool;
    let mut _4: T77_MutSlice;
    let mut _5: T0_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _5 = T0_RefSlice { f0: _6, f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T77_MutSlice { f0: _6, f1: _8 };
    _2 = f169_clone_in_bulk(_4, _5);
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A::into_values<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f291_into_values(mut _0: T110_Vec) -> T12_Vec {
    let mut _1: *mut u8;
    let mut _2: T12_Vec;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T14_Global;
    let mut _7: T111_Header;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: T110_Vec;
    let mut _12: usize;
    let mut _13: T13_Header;
    let mut _14: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T110_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T110_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T111_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(rt::pick(12, 24));
        _6 = _9.cast::<T14_Global>().read();
        _11 = _1.cast::<T110_Vec>().read();
        _10 = ();
        _12 = size_of::<T90_Slot>();
        _14 = _3;
        _13 = T13_Header { f0: _14, f1: _4, f2: _5 };
        _2 = T12_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `alloc::vec::gap::first_values<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f292_first_values(mut _0: T110_Vec, mut _1: usize) -> T12_Vec {
    let mut _2: *mut u8;
    let mut _3: T12_Vec;
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: T110_Vec;
    {
        let mut storage = core::mem::MaybeUninit::<T110_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T110_Vec>().write(_0);
        _4 = _2;
        _5 = f304_set_slot_count(_4, _1);
        _6 = _2.cast::<T110_Vec>().read();
        _3 = f291_into_values(_6);
        return _3;
    }
    rt::unreachable()
}

/// `core::num::unsigned::arithmetic::impl-usize::checked_add`
#[inline]
pub unsafe fn f293_checked_add(mut _0: usize, mut _1: usize) -> T46_Option {
    let mut _2: T46_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    _4 = !_0;
    _3 = _1 > _4;
    if _3 {
        _2 = T46_Option::v0();
    } else {
        _5 = rt::Int::add(_0, _1);
        _2 = T46_Option::v1(_5);
    }
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-usize::saturating_add`
#[inline]
pub unsafe fn f294_saturating_add(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::set_capacity<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f295_set_capacity(mut _0: *mut u8, mut _1: usize) -> T105_Result {
    let mut _2: T105_Result;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T80_Result;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T81_AllocError;
    let mut _12: T105_Result;
    let mut _16: u32;
    _4 = _0;
    _3 = _4;
    _6 = _0.wrapping_add(rt::pick(12, 24));
    _7 = rt::non_null(_3.cast::<*mut u8>().read());
    _8 = _3.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
    _5 = f305_reallocate_at(_6, _7, _8, _1);
    _16 = rt::Enum::variant_of(&_5);
    match _16 as u32 {
        0 => {
            _9 = rt::field::<_, *mut u8>(&_5, 0, 0);
            _10 = _9;
            _3.cast::<*mut u8>().write(_10);
        }
        1 => {
            _11 = rt::field::<_, T81_AllocError>(&_5, 1, 0);
            _12 = T105_Result::v1(_11);
            return _12;
        }
        _ => {
            rt::unreachable();
        }
    }
    _3.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_1);
    _2 = T105_Result::v0(());
    return _2;
}

/// `core::slice::copying::read_array<u8, 32>`
#[inline]
pub unsafe fn f296_read_array(mut _0: T0_RefSlice) -> [u8; 32] {
    let mut _1: [u8; 32];
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T91_MutSlice;
    let mut _6: T91_MutSlice;
    let mut _7: *mut u8;
    let mut _8: T0_RefSlice;
    let mut _9: *mut u8;
    let mut _11: usize;
    _3 = 32usize;
    _2 = _3 == 0usize;
    if _2 {
        _5 = f230_empty_mut();
        _11 = _5.f1;
        _9 = _5.f0;
        _6 = T91_MutSlice { f0: _9, f1: _11 };
        _4 = f306_to_mut_array(_6);
        _1 = _4.cast::<[u8; 32]>().read();
    } else {
        _11 = _0.f1;
        _9 = _0.f0;
        _8 = T0_RefSlice { f0: _9, f1: _11 };
        _7 = f307_to_array(_8);
        _1 = _7.cast::<[u8; 32]>().read();
    }
    return _1;
}

/// `core::cmp::blocks::start_alike<u8, impl core::cmp::scalars::impl-Scalar-for-u8>`
#[inline]
pub unsafe fn f297_start_alike(mut _0: T0_RefSlice, mut _1: T0_RefSlice) -> bool {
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
            _3 = f299_same(_7, _9);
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
            _4 = f299_same(_11, _13);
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
            _5 = f299_same(_15, _17);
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
            _6 = f299_same(_19, _21);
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
pub unsafe fn f298_pass_equal(mut _0: T0_RefSlice, mut _1: T0_RefSlice, mut _2: bool) -> T113_generated_5515cc7a453fbe40 {
    let mut _3: T113_generated_5515cc7a453fbe40;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: T87_generated_5515cc7a453fbe40;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: T113_generated_5515cc7a453fbe40;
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
    let mut _25: T0_RefSlice;
    let mut _26: T0_RefSlice;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: bool;
    let mut _30: T113_generated_5515cc7a453fbe40;
    let mut _31: usize;
    let mut _32: usize;
    let mut _33: bool;
    let mut _34: T0_RefSlice;
    let mut _35: T0_RefSlice;
    let mut _36: usize;
    let mut _37: T113_generated_5515cc7a453fbe40;
    let mut _38: *mut u8;
    let mut _40: usize;
    _10 = f52_len(_0);
    _11 = f52_len(_1);
    _9 = f73_min(_10, _11);
    _12 = f308_block_len();
    _8 = T87_generated_5515cc7a453fbe40 { f0: _9, f1: _12 };
    _4 = _8.f0;
    _5 = _8.f1;
    _15 = f309_is_word();
    _14 = !_15;
    _13 = T113_generated_5515cc7a453fbe40 { f0: 0usize, f1: _14 };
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
                        _25 = T0_RefSlice { f0: _38, f1: _40 };
                        _40 = _1.f1;
                        _38 = _1.f0;
                        _26 = T0_RefSlice { f0: _38, f1: _40 };
                        _27 = _6;
                        _28 = rt::Int::add(_6, _5);
                        _24 = f310_any_differs(_25, _26, _27, _28);
                        _23 = !_24;
                        if _23 {
                            _6 = rt::Int::add(_6, _5);
                            continue 'l1;
                        }
                        _29 = !_2;
                        if _29 {
                            _30 = T113_generated_5515cc7a453fbe40 { f0: _6, f1: true };
                            return _30;
                        }
                        _7 = false;
                        break 'b2;
                    }
                }
                _31 = _6;
                _32 = rt::Int::sub(_4, 16usize);
                _19 = f73_min(_31, _32);
                _40 = _0.f1;
                _38 = _0.f0;
                _34 = T0_RefSlice { f0: _38, f1: _40 };
                _40 = _1.f1;
                _38 = _1.f0;
                _35 = T0_RefSlice { f0: _38, f1: _40 };
                _36 = rt::Int::add(_19, 16usize);
                _33 = f310_any_differs(_34, _35, _19, _36);
                if _33 {
                    _37 = T113_generated_5515cc7a453fbe40 { f0: _6, f1: true };
                    return _37;
                }
                _6 = rt::Int::add(_19, 16usize);
            } else {
                break 'b0;
            }
        }
    }
    _3 = T113_generated_5515cc7a453fbe40 { f0: _6, f1: false };
    return _3;
}

/// `core::cmp::scalars::impl-Scalar-for-u8::same`
#[inline]
pub unsafe fn f299_same(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: u8;
    let mut _4: u8;
    _3 = _0.read();
    _4 = _1.read();
    _2 = _3 == _4;
    return _2;
}

/// `global::extern-reallocate`
#[inline(always)]
pub unsafe fn f300_extern_reallocate(a: *mut u8, b: usize, c: usize, d: usize, ) -> T89_Result {
    let block = rt::reallocate(a, b, c, d);
    if block.is_null() { T89_Result::v1(rt::zeroed()) } else { T89_Result::v0(block) }
}

/// `alloc::vec::buffer::make_room<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f301_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
        _8 = size_of::<T90_Slot>();
        _7 = f271_larger_capacity(_3, _4, _2, _8);
        _10 = rt::non_null(_0.cast::<*mut u8>().read());
        _9 = f311_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(rt::pick(4, 8)).cast::<usize>().write(_7);
    }
    return ();
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<u8>>`
#[inline]
pub unsafe fn f302_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T77_MutSlice {
    let mut _2: T77_MutSlice;
    let mut _3: T77_MutSlice;
    let mut _4: usize;
    let mut _5: T77_MutSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T90_Slot; 0]>();
    _6 = _0;
    _5 = T77_MutSlice { f0: _6, f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T77_MutSlice { f0: _7, f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T77_MutSlice { f0: _7, f1: _9 };
    return _2;
}

/// `core::slice::element<core::slot::Slot<u8>>`
#[inline]
pub unsafe fn f303_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T90_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A-2::set_slot_count<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f304_set_slot_count(mut _0: *mut u8, mut _1: usize) -> () {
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

/// `alloc::vec::buffer::reallocate_at<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f305_reallocate_at(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> T80_Result {
    let mut _4: T80_Result;
    let mut _5: *mut u8;
    let mut _6: T80_Result;
    let mut _7: *mut u8;
    let mut _8: T14_Global;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: T14_Global;
    {
        let mut storage = core::mem::MaybeUninit::<T14_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _7 = _0;
        _8 = _7.cast::<T14_Global>().read();
        _5.cast::<T14_Global>().write(_8);
        _9 = _5;
        _6 = f312_reallocate(_9, _1, _2, _3);
        _11 = _5.cast::<T14_Global>().read();
        _0.cast::<T14_Global>().write(_11);
        _10 = ();
        _4 = _6;
    }
    return _4;
}

/// `core::slice::views::to_mut_array<u8, 32>`
#[inline]
pub unsafe fn f306_to_mut_array(mut _0: T91_MutSlice) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = _0.f0;
    _1 = _2;
    return _1;
}

/// `core::slice::copying::to_array<u8, 32>`
#[inline]
pub unsafe fn f307_to_array(mut _0: T0_RefSlice) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    _3 = size_of::<[u8; 32]>();
    _2 = _0.f0;
    _1 = _2;
    return _1;
}

/// `core::cmp::blocks::block_len<u8>`
#[inline]
pub unsafe fn f308_block_len() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: usize;
    _1 = f313_size();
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
pub unsafe fn f309_is_word() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    _1 = f313_size();
    _0 = _1 == 8usize;
    return _0;
}

/// `core::cmp::blocks::any_differs<u8, impl core::cmp::scalars::impl-Scalar-for-u8>`
#[inline]
pub unsafe fn f310_any_differs(mut _0: T0_RefSlice, mut _1: T0_RefSlice, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: T0_RefSlice;
    let mut _8: T0_RefSlice;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: u64;
    let mut _12: T49_generated_5515cc7a453fbe40;
    let mut _13: T0_RefSlice;
    let mut _14: T49_generated_5515cc7a453fbe40;
    let mut _15: T49_generated_5515cc7a453fbe40;
    let mut _16: T0_RefSlice;
    let mut _17: T114_generated_2ddfb47c19085556;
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
    _5 = f309_is_word();
    if _5 {
        _6 = 0usize;
    } else {
        _6 = _2;
    }
    _14 = f74_split_at(_0, _6);
    _13 = _14.f1;
    _15 = f74_split_at(_1, _6);
    _16 = _15.f1;
    _12 = T49_generated_5515cc7a453fbe40 { f0: _13, f1: _16 };
    _7 = _12.f0;
    _8 = _12.f1;
    _18 = rt::Int::sub(_2, _6);
    _19 = rt::Int::sub(_3, _6);
    _17 = T114_generated_2ddfb47c19085556 { f0: _18, f1: _19, f2: 0u64 };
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
                _22 = f299_same(_23, _25);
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

/// `alloc::vec::buffer::grow_to<core::slot::Slot<u8>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f311_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T14_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T14_Global;
    _5 = size_of::<T90_Slot>();
    _6 = align_of::<T90_Slot>();
    {
        let mut storage = core::mem::MaybeUninit::<T14_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T14_Global>().read();
        _7.cast::<T14_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f164_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T14_Global>().read();
        _0.cast::<T14_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::buffer::reallocate<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f312_reallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> T80_Result {
    let mut _4: T80_Result;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: ();
    let mut _10: T80_Result;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T89_Result;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: T81_AllocError;
    let mut _22: u32;
    _7 = _3 == 0usize;
    if _7 {
        _9 = f125_deallocate_in(_0, _1, _2);
        _8 = f109_dangling_address();
        _13 = core::ptr::without_provenance_mut::<u8>(0usize);
        _12 = _13.with_addr(_8);
        _11 = _12;
        _10 = T80_Result::v0(_11);
        return _10;
    }
    _5 = size_of::<u8>();
    _6 = align_of::<u8>();
    _15 = _1;
    _14 = f229_resize(_0, _15, _2, _3, _5, _6);
    _22 = rt::Enum::variant_of(&_14);
    match _22 as u32 {
        0 => {
            _16 = rt::field::<_, *mut u8>(&_14, 0, rt::pick(4, 8));
            _17 = _16;
            _4 = T80_Result::v0(_17);
        }
        1 => {
            _18 = rt::field::<_, T81_AllocError>(&_14, 1, rt::pick(4, 8));
            _4 = T80_Result::v1(_18);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _4;
}

/// `core::cmp::blocks::size<u8>`
#[inline]
pub unsafe fn f313_size() -> usize {
    let mut _0: usize;
    _0 = size_of::<u8>();
    return _0;
}

