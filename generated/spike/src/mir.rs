// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![allow(clippy::undocumented_unsafe_blocks)]

use crate::rt;

#[cfg(not(all(target_endian = "little", any(target_pointer_width = "64", target_arch = "wasm32"))))]
compile_error!("mir2rs translates for little-endian targets with 64 bits, and for wasm32");

#[cfg(not(target_pointer_width = "64"))]
compile_error!("Rattle proved `spike` only for x86_64-linux, which has 64 bits");

/// `core::slice::RefSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T1_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T1_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T1_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T1_RefSlice, f1) == rt::pick(4, 8)); };

/// `spike::Summable`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T0_Summable {
    pub f0: T1_RefSlice,
}
const _: () = { rt::check_layout::<T0_Summable>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T0_Summable, f0) == 0); };

/// `core::result::Result<spike::Summable, ()>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T2_Result(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T2_Result>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T2_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T0_Summable) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: ()) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put(start, 0, f0); rt::put_tag(start, 0, 4, 0); } else { rt::put(start, 0, f0); rt::put_tag(start, 0, 8, 0); }
        it
    }

}

impl rt::Enum for T2_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 1, _ => 0 } } else { match rt::tag(start, 0, 8) { 0 => 1, _ => 0 } }
    }
}

/// `spike::Cell`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T3_Cell {
    pub f1: u32,
    pub f2: u16,
    pub f0: u8,
}
const _: () = { rt::check_layout::<T3_Cell>(8, 4); assert!(core::mem::offset_of!(T3_Cell, f1) == 0); assert!(core::mem::offset_of!(T3_Cell, f2) == 4); assert!(core::mem::offset_of!(T3_Cell, f0) == 6); };

/// `spike::sum_of`
pub unsafe fn f0_sum_of(mut _0: T0_Summable) -> u64 {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: T1_RefSlice = rt::zeroed();
    let mut _4: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T0_Summable>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T0_Summable>().write(_0);
        _6 = _1.wrapping_add(rt::pick(4, 8)).cast::<usize>().read();
        _4 = _1.cast::<*mut u8>().read();
        _3 = T1_RefSlice { f0: _4, f1: _6 };
        _2 = f3_sum(_3);
        return _2;
    }
    rt::unreachable()
}

/// `spike::tally`
pub unsafe fn f1_tally(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: u64 = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: T3_Cell = rt::zeroed();
    let mut _7: [T3_Cell; 4] = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: u8 = rt::zeroed();
    let mut _12: *mut u8 = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: u8 = rt::zeroed();
    let mut _16: u8 = rt::zeroed();
    let mut _17: u8 = rt::zeroed();
    let mut _18: u8 = rt::zeroed();
    let mut _19: u16 = rt::zeroed();
    let mut _20: u16 = rt::zeroed();
    let mut _21: u16 = rt::zeroed();
    let mut _22: u16 = rt::zeroed();
    let mut _23: u32 = rt::zeroed();
    let mut _24: u32 = rt::zeroed();
    let mut _25: u32 = rt::zeroed();
    let mut _26: u64 = rt::zeroed();
    let mut _27: usize = rt::zeroed();
    let mut _28: bool = rt::zeroed();
    let mut _29: u8 = rt::zeroed();
    let mut _30: u32 = rt::zeroed();
    let mut _31: u16 = rt::zeroed();
    let mut _32: usize = rt::zeroed();
    let mut _33: u64 = rt::zeroed();
    let mut _34: u64 = rt::zeroed();
    let mut _35: u64 = rt::zeroed();
    let mut _36: u64 = rt::zeroed();
    let mut _37: u64 = rt::zeroed();
    let mut _38: u64 = rt::zeroed();
    let mut _39: *mut u8 = rt::zeroed();
    let mut _41: usize = rt::zeroed();
    let mut _45: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<[T3_Cell; 4]>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = T3_Cell { f0: 0u8, f1: 0u32, f2: 0u16 };
        _7 = [_6; 4];
        _2.cast::<[T3_Cell; 4]>().write(_7);
        _3 = 0usize;
        'b0: {
            'l1: loop {
                _9 = _3;
                _10 = f4_len(_0);
                _8 = _9 < _10;
                if _8 {
                    _13 = _3;
                    _41 = _0.f1;
                    _39 = _0.f0;
                    _41 = rt::Int::sub(_41, _13);
                    _41 = rt::Int::sub(_41, 1usize);
                    _45 = _39.wrapping_add(_13);
                    _11 = _45.read();
                    _3 = rt::Int::add(_3, 1usize);
                    _15 = rt::Int::rem(_11, 4u8);
                    _14 = _15 as usize;
                    _45 = _2.cast::<T3_Cell>().wrapping_add(_14).cast::<u8>();
                    _12 = _45;
                    _16 = _11;
                    match _16 as u8 {
                        0 => {
                            continue 'l1;
                        }
                        9 | 10 | 32 => {
                            _18 = _12.wrapping_add(6).read();
                            _17 = f5_wrapping_add(_18, _11);
                            _12.wrapping_add(6).write(_17);
                        }
                        255 => {
                            break 'b0;
                        }
                        _ => {
                            _21 = _12.wrapping_add(4).cast::<u16>().read();
                            _20 = f6_wrapping_mul(_21, 31u16);
                            _22 = _11 as u16;
                            _19 = _20 ^ _22;
                            _12.wrapping_add(4).cast::<u16>().write(_19);
                        }
                    }
                    _24 = _12.cast::<u32>().read();
                    _25 = _11 as u32;
                    _23 = f7_wrapping_sub(_24, _25);
                    _12.cast::<u32>().write(_23);
                } else {
                    break 'b0;
                }
            }
        }
        _27 = f4_len(_0);
        _26 = _27 as u64;
        _4 = 14695981039346656037u64 ^ _26;
        _5 = 0usize;
        'b2: {
            'l3: loop {
                _28 = _5 < 4usize;
                if _28 {
                    _32 = _5;
                    _45 = _2.cast::<T3_Cell>().wrapping_add(_32).cast::<u8>();
                    _29 = _45.wrapping_add(6).read();
                    _45 = _2.cast::<T3_Cell>().wrapping_add(_32).cast::<u8>();
                    _30 = _45.cast::<u32>().read();
                    _45 = _2.cast::<T3_Cell>().wrapping_add(_32).cast::<u8>();
                    _31 = _45.wrapping_add(4).cast::<u16>().read();
                    _33 = f8_wrapping_mul(_4, 1099511628211u64);
                    _34 = _29 as u64;
                    _4 = _33 ^ _34;
                    _35 = f8_wrapping_mul(_4, 1099511628211u64);
                    _36 = _30 as u64;
                    _4 = _35 ^ _36;
                    _37 = f8_wrapping_mul(_4, 1099511628211u64);
                    _38 = _31 as u64;
                    _4 = _37 ^ _38;
                    _5 = rt::Int::add(_5, 1usize);
                } else {
                    break 'b2;
                }
            }
        }
        _1 = _4;
    }
    return _1;
}

/// `spike::impl-TryFrom-a-u8-for-Summable-a::try_from`
pub unsafe fn f2_try_from(mut _0: T1_RefSlice) -> T2_Result {
    let mut _1: T2_Result = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T0_Summable = rt::zeroed();
    let mut _5: T1_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _3 = f4_len(_0);
    _2 = _3 <= { const WORD: usize = rt::word(72057594037927936u64); WORD };
    if _2 {
        _8 = _0.f1;
        _6 = _0.f0;
        _5 = T1_RefSlice { f0: _6, f1: _8 };
        _4 = T0_Summable { f0: _5 };
        _1 = T2_Result::v0(_4);
    } else {
        _1 = T2_Result::v1(());
    }
    return _1;
}

/// `spike::sum`
pub unsafe fn f3_sum(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64 = rt::zeroed();
    let mut _2: u64 = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: u64 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: u8 = rt::zeroed();
    let mut _10: *mut u8 = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _16: *mut u8 = rt::zeroed();
    _2 = 0u64;
    _3 = 0usize;
    'b0: {
        'l1: loop {
            _5 = _3;
            _6 = f4_len(_0);
            _4 = _5 < _6;
            if _4 {
                _8 = _3;
                _12 = _0.f1;
                _10 = _0.f0;
                _12 = rt::Int::sub(_12, _8);
                _12 = rt::Int::sub(_12, 1usize);
                _16 = _10.wrapping_add(_8);
                _9 = _16.read();
                _7 = _9 as u64;
                _2 = rt::Int::add(_2, _7);
                _3 = rt::Int::add(_3, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _1 = _2;
    return _1;
}

/// `core::slice::impl-RefSlice-a-T-3::len<u8>`
pub unsafe fn f4_len(mut _0: T1_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u8::wrapping_add`
pub unsafe fn f5_wrapping_add(mut _0: u8, mut _1: u8) -> u8 {
    let mut _2: u8 = rt::zeroed();
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u16::wrapping_mul`
pub unsafe fn f6_wrapping_mul(mut _0: u16, mut _1: u16) -> u16 {
    let mut _2: u16 = rt::zeroed();
    _2 = _0.wrapping_mul(_1);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u32::wrapping_sub`
pub unsafe fn f7_wrapping_sub(mut _0: u32, mut _1: u32) -> u32 {
    let mut _2: u32 = rt::zeroed();
    _2 = _0.wrapping_sub(_1);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_mul`
pub unsafe fn f8_wrapping_mul(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64 = rt::zeroed();
    _2 = _0.wrapping_mul(_1);
    return _2;
}

