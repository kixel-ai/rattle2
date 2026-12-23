// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![allow(clippy::undocumented_unsafe_blocks)]

use crate::rt;

#[cfg(not(all(target_endian = "little", any(target_pointer_width = "64", target_arch = "wasm32"))))]
compile_error!("mir2rs translates for little-endian targets with 64 bits, and for wasm32");

/// `comb::Tapset`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T0_Tapset(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T0_Tapset>(1, 1); };

impl T0_Tapset {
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

}

impl rt::Enum for T0_Tapset {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, 2 => 2, _ => rt::unreachable() }
    }
}

/// `comb::Filter`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T1_Filter {
    pub f0: usize,
    pub f1: f32,
    pub f2: T0_Tapset,
}
const _: () = { rt::check_layout::<T1_Filter>(rt::pick(12, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T1_Filter, f0) == 0); assert!(core::mem::offset_of!(T1_Filter, f1) == rt::pick(4, 8)); assert!(core::mem::offset_of!(T1_Filter, f2) == rt::pick(8, 12)); };

/// `core::slice::RefSlice<maybe_nan_f32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T4_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T4_RefSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T4_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T4_RefSlice, f1) == rt::pick(4, 8)); };

/// `comb::Window`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T3_Window {
    pub f0: T4_RefSlice,
}
const _: () = { rt::check_layout::<T3_Window>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T3_Window, f0) == 0); };

/// `core::option::Option<comb::Window>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T2_Option(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T2_Option>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T2_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 0, 4, 0); } else { rt::put_tag(start, 0, 8, 0); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T3_Window) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T2_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8) { 0 => 0, _ => 1 } }
    }
}

/// `comb::Fade`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T5_Fade {
    pub f0: T1_Filter,
    pub f1: T1_Filter,
    pub f2: T2_Option,
}
const _: () = { rt::check_layout::<T5_Fade>(rt::pick(32, 48), rt::pick(4, 8)); assert!(core::mem::offset_of!(T5_Fade, f0) == 0); assert!(core::mem::offset_of!(T5_Fade, f1) == rt::pick(12, 16)); assert!(core::mem::offset_of!(T5_Fade, f2) == rt::pick(24, 32)); };

/// `comb::Comb`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T7_Comb {
    pub f0: T5_Fade,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T7_Comb>(rt::pick(40, 64), rt::pick(4, 8)); assert!(core::mem::offset_of!(T7_Comb, f0) == 0); assert!(core::mem::offset_of!(T7_Comb, f1) == rt::pick(32, 48)); assert!(core::mem::offset_of!(T7_Comb, f2) == rt::pick(36, 56)); };

/// `core::option::Option<comb::Comb>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T6_Option(rt::Blob<{ rt::pick(4, 8) }, { rt::pick(10, 8) }>);
const _: () = { rt::check_layout::<T6_Option>(rt::pick(40, 64), rt::pick(4, 8)); };

impl T6_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if size_of::<usize>() == 4 { rt::put_tag(start, 8, 1, 255); } else { rt::put_tag(start, 12, 1, 255); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T7_Comb) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T6_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 8, 1) { 255 => 0, _ => 1 } } else { match rt::tag(start, 12, 1) { 255 => 0, _ => 1 } }
    }
}

/// `core::slice::MutSlice<maybe_nan_f32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T8_MutSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T8_MutSlice>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T8_MutSlice, f0) == 0); assert!(core::mem::offset_of!(T8_MutSlice, f1) == rt::pick(4, 8)); };

/// `core::result::Result<(), ()>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T9_Result(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T9_Result>(1, 1); };

impl T9_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: ()) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: ()) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1);
        it
    }

}

impl rt::Enum for T9_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::result::Result<comb::Tapset, ()>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T10_Result(rt::Blob<{ 1 }, { 1 }>);
const _: () = { rt::check_layout::<T10_Result>(1, 1); };

impl T10_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T0_Tapset) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: ()) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0); rt::put_tag(start, 0, 1, 255);
        it
    }

}

impl rt::Enum for T10_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        match rt::tag(start, 0, 1) { 255 => 1, _ => 0 }
    }
}

/// `core::result::Result<comb::Window, ()>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T11_Result(rt::Blob<{ rt::pick(4, 8) }, { 2 }>);
const _: () = { rt::check_layout::<T11_Result>(rt::pick(8, 16), rt::pick(4, 8)); };

impl T11_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T3_Window) -> Self {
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

impl rt::Enum for T11_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8) -> u32 {
        if size_of::<usize>() == 4 { match rt::tag(start, 0, 4) { 0 => 1, _ => 0 } } else { match rt::tag(start, 0, 8) { 0 => 1, _ => 0 } }
    }
}

/// `generated_5515cc7a453fbe40<usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T12_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T12_generated_5515cc7a453fbe40>(rt::pick(8, 16), rt::pick(4, 8)); assert!(core::mem::offset_of!(T12_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T12_generated_5515cc7a453fbe40, f1) == rt::pick(4, 8)); };

/// `comb::Taps`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T13_Taps {
    pub f0: f32,
    pub f1: f32,
    pub f2: f32,
}
const _: () = { rt::check_layout::<T13_Taps>(12, 4); assert!(core::mem::offset_of!(T13_Taps, f0) == 0); assert!(core::mem::offset_of!(T13_Taps, f1) == 4); assert!(core::mem::offset_of!(T13_Taps, f2) == 8); };

/// `generated_2ddfb47c19085556<f32, f32, f32>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T14_generated_2ddfb47c19085556 {
    pub f0: f32,
    pub f1: f32,
    pub f2: f32,
}
const _: () = { rt::check_layout::<T14_generated_2ddfb47c19085556>(12, 4); assert!(core::mem::offset_of!(T14_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T14_generated_2ddfb47c19085556, f1) == 4); assert!(core::mem::offset_of!(T14_generated_2ddfb47c19085556, f2) == 8); };

/// `comb::filter`
pub unsafe fn f0_filter(mut _0: usize, mut _1: f32, mut _2: T0_Tapset) -> T1_Filter {
    let mut _3: T1_Filter = rt::zeroed();
    let mut _4: usize = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    _5 = _0 < 15usize;
    if _5 {
        _4 = 15usize;
    } else {
        _4 = _0;
    }
    _3 = T1_Filter { f0: _4, f1: _1, f2: _2 };
    return _3;
}

/// `comb::fade`
pub unsafe fn f1_fade(mut _0: T1_Filter, mut _1: T1_Filter, mut _2: T2_Option) -> T5_Fade {
    let mut _3: T5_Fade = rt::zeroed();
    _3 = T5_Fade { f0: _0, f1: _1, f2: _2 };
    return _3;
}

/// `comb::comb`
pub unsafe fn f2_comb(mut _0: T5_Fade, mut _1: usize, mut _2: usize) -> T6_Option {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T6_Option = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: T6_Option = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: bool = rt::zeroed();
    let mut _15: *mut u8 = rt::zeroed();
    let mut _16: T6_Option = rt::zeroed();
    let mut _17: T7_Comb = rt::zeroed();
    let mut _18: T5_Fade = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T5_Fade>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T5_Fade>().write(_0);
        'b0: {
            'b1: {
                'b2: {
                    'b3: {
                        'b4: {
                            'b5: {
                                _5 = _1 < 2usize;
                                if _5 {
                                } else {
                                    break 'b5;
                                }
                                break 'b4;
                            }
                            _8 = rt::Int::sub(_1, 2usize);
                            _9 = _3.cast::<usize>().read();
                            _6 = _8 < _9;
                            if _6 {
                            } else {
                                break 'b3;
                            }
                        }
                        break 'b2;
                    }
                    _10 = rt::Int::sub(_1, 2usize);
                    _11 = _3.wrapping_add(rt::pick(12, 16)).cast::<usize>().read();
                    _7 = _10 < _11;
                    if _7 {
                    } else {
                        break 'b1;
                    }
                }
                _12 = T6_Option::v0();
                return _12;
            }
        }
        'b6: {
            'b7: {
                _15 = _3.wrapping_add(rt::pick(24, 32));
                _13 = f8_is_some(_15);
                if _13 {
                } else {
                    break 'b7;
                }
                _14 = _2 < 120usize;
                if _14 {
                } else {
                    break 'b7;
                }
                _16 = T6_Option::v0();
                return _16;
            }
        }
        _18 = _3.cast::<T5_Fade>().read();
        _17 = T7_Comb { f0: _18, f1: _1, f2: _2 };
        _4 = T6_Option::v1(_17);
        return _4;
    }
    rt::unreachable()
}

/// `comb::filter_in_place`
pub unsafe fn f3_filter_in_place(mut _0: T8_MutSlice, mut _1: T7_Comb) -> T9_Result {
    let mut _2: *mut u8 = rt::zeroed();
    let mut _3: T9_Result = rt::zeroed();
    let mut _4: f32 = rt::zeroed();
    let mut _5: *mut u8 = rt::zeroed();
    let mut _6: usize = rt::zeroed();
    let mut _7: usize = rt::zeroed();
    let mut _8: f32 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: bool = rt::zeroed();
    let mut _13: bool = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: T4_RefSlice = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: usize = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: T4_RefSlice = rt::zeroed();
    let mut _20: usize = rt::zeroed();
    let mut _21: usize = rt::zeroed();
    let mut _22: T9_Result = rt::zeroed();
    let mut _23: bool = rt::zeroed();
    let mut _24: bool = rt::zeroed();
    let mut _25: f32 = rt::zeroed();
    let mut _26: f32 = rt::zeroed();
    let mut _27: T9_Result = rt::zeroed();
    let mut _28: T5_Fade = rt::zeroed();
    let mut _29: T12_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _30: usize = rt::zeroed();
    let mut _31: usize = rt::zeroed();
    let mut _32: T3_Window = rt::zeroed();
    let mut _33: bool = rt::zeroed();
    let mut _34: bool = rt::zeroed();
    let mut _35: *mut u8 = rt::zeroed();
    let mut _36: T4_RefSlice = rt::zeroed();
    let mut _37: T13_Taps = rt::zeroed();
    let mut _38: T13_Taps = rt::zeroed();
    let mut _39: f32 = rt::zeroed();
    let mut _40: f32 = rt::zeroed();
    let mut _41: f32 = rt::zeroed();
    let mut _42: f32 = rt::zeroed();
    let mut _43: f32 = rt::zeroed();
    let mut _44: T1_Filter = rt::zeroed();
    let mut _45: T1_Filter = rt::zeroed();
    let mut _46: usize = rt::zeroed();
    let mut _47: usize = rt::zeroed();
    let mut _48: usize = rt::zeroed();
    let mut _49: usize = rt::zeroed();
    let mut _50: usize = rt::zeroed();
    let mut _51: usize = rt::zeroed();
    let mut _52: usize = rt::zeroed();
    let mut _53: bool = rt::zeroed();
    let mut _54: usize = rt::zeroed();
    let mut _55: f32 = rt::zeroed();
    let mut _56: f32 = rt::zeroed();
    let mut _57: usize = rt::zeroed();
    let mut _58: f32 = rt::zeroed();
    let mut _59: usize = rt::zeroed();
    let mut _60: usize = rt::zeroed();
    let mut _61: usize = rt::zeroed();
    let mut _62: f32 = rt::zeroed();
    let mut _63: usize = rt::zeroed();
    let mut _64: usize = rt::zeroed();
    let mut _65: f32 = rt::zeroed();
    let mut _66: usize = rt::zeroed();
    let mut _67: f32 = rt::zeroed();
    let mut _68: f32 = rt::zeroed();
    let mut _69: f32 = rt::zeroed();
    let mut _70: f32 = rt::zeroed();
    let mut _71: f32 = rt::zeroed();
    let mut _72: f32 = rt::zeroed();
    let mut _73: usize = rt::zeroed();
    let mut _74: f32 = rt::zeroed();
    let mut _75: f32 = rt::zeroed();
    let mut _76: f32 = rt::zeroed();
    let mut _77: usize = rt::zeroed();
    let mut _78: f32 = rt::zeroed();
    let mut _79: f32 = rt::zeroed();
    let mut _80: f32 = rt::zeroed();
    let mut _81: f32 = rt::zeroed();
    let mut _82: f32 = rt::zeroed();
    let mut _83: usize = rt::zeroed();
    let mut _84: usize = rt::zeroed();
    let mut _85: f32 = rt::zeroed();
    let mut _86: f32 = rt::zeroed();
    let mut _87: f32 = rt::zeroed();
    let mut _88: f32 = rt::zeroed();
    let mut _89: f32 = rt::zeroed();
    let mut _90: usize = rt::zeroed();
    let mut _91: usize = rt::zeroed();
    let mut _92: f32 = rt::zeroed();
    let mut _93: f32 = rt::zeroed();
    let mut _94: f32 = rt::zeroed();
    let mut _95: f32 = rt::zeroed();
    let mut _96: f32 = rt::zeroed();
    let mut _97: f32 = rt::zeroed();
    let mut _98: f32 = rt::zeroed();
    let mut _99: f32 = rt::zeroed();
    let mut _100: f32 = rt::zeroed();
    let mut _101: f32 = rt::zeroed();
    let mut _102: f32 = rt::zeroed();
    let mut _103: f32 = rt::zeroed();
    let mut _104: f32 = rt::zeroed();
    let mut _105: f32 = rt::zeroed();
    let mut _106: f32 = rt::zeroed();
    let mut _107: f32 = rt::zeroed();
    let mut _108: f32 = rt::zeroed();
    let mut _109: usize = rt::zeroed();
    let mut _110: usize = rt::zeroed();
    let mut _111: f32 = rt::zeroed();
    let mut _112: f32 = rt::zeroed();
    let mut _113: f32 = rt::zeroed();
    let mut _114: bool = rt::zeroed();
    let mut _115: f32 = rt::zeroed();
    let mut _116: T13_Taps = rt::zeroed();
    let mut _117: f32 = rt::zeroed();
    let mut _118: f32 = rt::zeroed();
    let mut _119: f32 = rt::zeroed();
    let mut _120: f32 = rt::zeroed();
    let mut _121: T1_Filter = rt::zeroed();
    let mut _122: usize = rt::zeroed();
    let mut _123: usize = rt::zeroed();
    let mut _124: usize = rt::zeroed();
    let mut _125: usize = rt::zeroed();
    let mut _126: usize = rt::zeroed();
    let mut _127: usize = rt::zeroed();
    let mut _128: usize = rt::zeroed();
    let mut _129: usize = rt::zeroed();
    let mut _130: usize = rt::zeroed();
    let mut _131: usize = rt::zeroed();
    let mut _132: usize = rt::zeroed();
    let mut _133: bool = rt::zeroed();
    let mut _134: f32 = rt::zeroed();
    let mut _135: f32 = rt::zeroed();
    let mut _136: usize = rt::zeroed();
    let mut _137: usize = rt::zeroed();
    let mut _138: usize = rt::zeroed();
    let mut _139: f32 = rt::zeroed();
    let mut _140: f32 = rt::zeroed();
    let mut _141: f32 = rt::zeroed();
    let mut _142: usize = rt::zeroed();
    let mut _143: f32 = rt::zeroed();
    let mut _144: f32 = rt::zeroed();
    let mut _145: f32 = rt::zeroed();
    let mut _146: f32 = rt::zeroed();
    let mut _147: f32 = rt::zeroed();
    let mut _148: f32 = rt::zeroed();
    let mut _149: f32 = rt::zeroed();
    let mut _150: f32 = rt::zeroed();
    let mut _151: usize = rt::zeroed();
    let mut _152: usize = rt::zeroed();
    let mut _153: f32 = rt::zeroed();
    let mut _154: f32 = rt::zeroed();
    let mut _155: f32 = rt::zeroed();
    let mut _156: *mut u8 = rt::zeroed();
    let mut _158: usize = rt::zeroed();
    let mut _159: u32 = rt::zeroed();
    let mut _162: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T7_Comb>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T7_Comb>().write(_1);
        {
            let mut storage = core::mem::MaybeUninit::<T5_Fade>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            'b0: {
                'b1: {
                    'b2: {
                        'b3: {
                            _158 = _0.f1;
                            _156 = _0.f0;
                            _15 = T4_RefSlice { f0: _156, f1: _158 };
                            _14 = f9_len(_15);
                            _16 = _2.wrapping_add(rt::pick(32, 48)).cast::<usize>().read();
                            _12 = _14 < _16;
                            if _12 {
                            } else {
                                break 'b3;
                            }
                            break 'b2;
                        }
                        _158 = _0.f1;
                        _156 = _0.f0;
                        _19 = T4_RefSlice { f0: _156, f1: _158 };
                        _18 = f9_len(_19);
                        _20 = _2.wrapping_add(rt::pick(32, 48)).cast::<usize>().read();
                        _17 = rt::Int::sub(_18, _20);
                        _21 = _2.wrapping_add(rt::pick(36, 56)).cast::<usize>().read();
                        _13 = _17 < _21;
                        if _13 {
                        } else {
                            break 'b1;
                        }
                    }
                    _22 = T9_Result::v1(());
                    return _22;
                }
            }
            _4 = f10_new(f32::from_bits(0x0));
            'b4: {
                'b5: {
                    _25 = _2.wrapping_add(rt::pick(4, 8)).cast::<f32>().read();
                    _23 = _25 == _4;
                    if _23 {
                    } else {
                        break 'b5;
                    }
                    _26 = _2.wrapping_add(rt::pick(16, 24)).cast::<f32>().read();
                    _24 = _26 == _4;
                    if _24 {
                    } else {
                        break 'b5;
                    }
                    _27 = T9_Result::v0(());
                    return _27;
                }
            }
            _28 = _2.cast::<T5_Fade>().read();
            _5.cast::<T5_Fade>().write(_28);
            _6 = _2.wrapping_add(rt::pick(32, 48)).cast::<usize>().read();
            _7 = _2.wrapping_add(rt::pick(36, 56)).cast::<usize>().read();
            _8 = f10_new(f32::from_bits(0x0));
            _30 = _5.cast::<usize>().read();
            _31 = _5.wrapping_add(rt::pick(12, 16)).cast::<usize>().read();
            _29 = T12_generated_5515cc7a453fbe40 { f0: _30, f1: _31 };
            _9 = _29.f0;
            _10 = _29.f1;
            _11 = 0usize;
            'b6: {
                'b7: {
                    _159 = <T2_Option as rt::Enum>::variant(_5.wrapping_add(rt::pick(24, 32)));
                    match _159 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b7;
                        }
                    }
                    _32 = _5.wrapping_add(rt::pick(24, 32)).cast::<T3_Window>().read();
                    _35 = _5;
                    _34 = f11_is_same(_35);
                    _33 = !_34;
                    if _33 {
                    } else {
                        break 'b7;
                    }
                    _36 = _32.f0;
                    _44 = _5.cast::<T1_Filter>().read();
                    _37 = f12_taps(_44);
                    _45 = _5.wrapping_add(rt::pick(12, 16)).cast::<T1_Filter>().read();
                    _38 = f12_taps(_45);
                    _39 = f10_new(f32::from_bits(0x3f800000));
                    _47 = rt::Int::add(_6, 1usize);
                    _46 = rt::Int::sub(_47, _10);
                    _158 = _0.f1;
                    _156 = _0.f0;
                    _158 = rt::Int::sub(_158, _46);
                    _158 = rt::Int::sub(_158, 1usize);
                    _162 = _156.cast::<f32>().wrapping_add(_46).cast::<u8>();
                    _40 = _162.cast::<f32>().read();
                    _48 = rt::Int::sub(_6, _10);
                    _158 = _0.f1;
                    _156 = _0.f0;
                    _158 = rt::Int::sub(_158, _48);
                    _158 = rt::Int::sub(_158, 1usize);
                    _162 = _156.cast::<f32>().wrapping_add(_48).cast::<u8>();
                    _41 = _162.cast::<f32>().read();
                    _50 = rt::Int::sub(_6, _10);
                    _49 = rt::Int::sub(_50, 1usize);
                    _158 = _0.f1;
                    _156 = _0.f0;
                    _158 = rt::Int::sub(_158, _49);
                    _158 = rt::Int::sub(_158, 1usize);
                    _162 = _156.cast::<f32>().wrapping_add(_49).cast::<u8>();
                    _42 = _162.cast::<f32>().read();
                    _52 = rt::Int::sub(_6, _10);
                    _51 = rt::Int::sub(_52, 2usize);
                    _158 = _0.f1;
                    _156 = _0.f0;
                    _158 = rt::Int::sub(_158, _51);
                    _158 = rt::Int::sub(_158, 1usize);
                    _162 = _156.cast::<f32>().wrapping_add(_51).cast::<u8>();
                    _43 = _162.cast::<f32>().read();
                    'b8: {
                        'l9: loop {
                            _54 = _11;
                            _53 = _54 < 120usize;
                            if _53 {
                                _60 = rt::Int::add(_6, _11);
                                _61 = rt::Int::sub(_10, 2usize);
                                _59 = rt::Int::sub(_60, _61);
                                _158 = _0.f1;
                                _156 = _0.f0;
                                _158 = rt::Int::sub(_158, _59);
                                _158 = rt::Int::sub(_158, 1usize);
                                _162 = _156.cast::<f32>().wrapping_add(_59).cast::<u8>();
                                _55 = _162.cast::<f32>().read();
                                _63 = _11;
                                _158 = _36.f1;
                                _156 = _36.f0;
                                _158 = rt::Int::sub(_158, _63);
                                _158 = rt::Int::sub(_158, 1usize);
                                _162 = _156.cast::<f32>().wrapping_add(_63).cast::<u8>();
                                _62 = _162.cast::<f32>().read();
                                _64 = _11;
                                _158 = _36.f1;
                                _156 = _36.f0;
                                _158 = rt::Int::sub(_158, _64);
                                _158 = rt::Int::sub(_158, 1usize);
                                _162 = _156.cast::<f32>().wrapping_add(_64).cast::<u8>();
                                _65 = _162.cast::<f32>().read();
                                _56 = _62 * _65;
                                _66 = rt::Int::add(_6, _11);
                                _57 = rt::Int::sub(_66, _9);
                                _73 = rt::Int::add(_6, _11);
                                _158 = _0.f1;
                                _156 = _0.f0;
                                _158 = rt::Int::sub(_158, _73);
                                _158 = rt::Int::sub(_158, 1usize);
                                _162 = _156.cast::<f32>().wrapping_add(_73).cast::<u8>();
                                _72 = _162.cast::<f32>().read();
                                _76 = _39 - _56;
                                _100 = _37.f0;
                                _75 = _76 * _100;
                                _77 = _57;
                                _158 = _0.f1;
                                _156 = _0.f0;
                                _158 = rt::Int::sub(_158, _77);
                                _158 = rt::Int::sub(_158, 1usize);
                                _162 = _156.cast::<f32>().wrapping_add(_77).cast::<u8>();
                                _101 = _162.cast::<f32>().read();
                                _74 = _75 * _101;
                                _71 = _72 + _74;
                                _80 = _39 - _56;
                                _102 = _37.f1;
                                _79 = _80 * _102;
                                _83 = rt::Int::add(_57, 1usize);
                                _158 = _0.f1;
                                _156 = _0.f0;
                                _158 = rt::Int::sub(_158, _83);
                                _158 = rt::Int::sub(_158, 1usize);
                                _162 = _156.cast::<f32>().wrapping_add(_83).cast::<u8>();
                                _82 = _162.cast::<f32>().read();
                                _84 = rt::Int::sub(_57, 1usize);
                                _158 = _0.f1;
                                _156 = _0.f0;
                                _158 = rt::Int::sub(_158, _84);
                                _158 = rt::Int::sub(_158, 1usize);
                                _162 = _156.cast::<f32>().wrapping_add(_84).cast::<u8>();
                                _103 = _162.cast::<f32>().read();
                                _81 = _82 + _103;
                                _78 = _79 * _81;
                                _70 = _71 + _78;
                                _87 = _39 - _56;
                                _104 = _37.f2;
                                _86 = _87 * _104;
                                _90 = rt::Int::add(_57, 2usize);
                                _158 = _0.f1;
                                _156 = _0.f0;
                                _158 = rt::Int::sub(_158, _90);
                                _158 = rt::Int::sub(_158, 1usize);
                                _162 = _156.cast::<f32>().wrapping_add(_90).cast::<u8>();
                                _89 = _162.cast::<f32>().read();
                                _91 = rt::Int::sub(_57, 2usize);
                                _158 = _0.f1;
                                _156 = _0.f0;
                                _158 = rt::Int::sub(_158, _91);
                                _158 = rt::Int::sub(_158, 1usize);
                                _162 = _156.cast::<f32>().wrapping_add(_91).cast::<u8>();
                                _105 = _162.cast::<f32>().read();
                                _88 = _89 + _105;
                                _85 = _86 * _88;
                                _69 = _70 + _85;
                                _106 = _38.f0;
                                _93 = _56 * _106;
                                _92 = _93 * _41;
                                _68 = _69 + _92;
                                _107 = _38.f1;
                                _95 = _56 * _107;
                                _96 = _40 + _42;
                                _94 = _95 * _96;
                                _67 = _68 + _94;
                                _108 = _38.f2;
                                _98 = _56 * _108;
                                _99 = _55 + _43;
                                _97 = _98 * _99;
                                _58 = _67 + _97;
                                _110 = _2.wrapping_add(rt::pick(32, 48)).cast::<usize>().read();
                                _109 = rt::Int::add(_110, _11);
                                _158 = _0.f1;
                                _156 = _0.f0;
                                _158 = rt::Int::sub(_158, _109);
                                _158 = rt::Int::sub(_158, 1usize);
                                _162 = _156.cast::<f32>().wrapping_add(_109).cast::<u8>();
                                _162.cast::<f32>().write(_58);
                                _111 = _42;
                                _43 = _111;
                                _112 = _41;
                                _42 = _112;
                                _113 = _40;
                                _41 = _113;
                                _40 = _55;
                                _11 = rt::Int::add(_11, 1usize);
                            } else {
                                break 'b8;
                            }
                        }
                    }
                    break 'b6;
                }
            }
            _115 = _5.wrapping_add(rt::pick(16, 24)).cast::<f32>().read();
            _114 = _115 != _8;
            if _114 {
                _121 = _5.wrapping_add(rt::pick(12, 16)).cast::<T1_Filter>().read();
                _116 = f12_taps(_121);
                _124 = rt::Int::add(_6, _11);
                _123 = rt::Int::sub(_124, _10);
                _122 = rt::Int::sub(_123, 2usize);
                _158 = _0.f1;
                _156 = _0.f0;
                _158 = rt::Int::sub(_158, _122);
                _158 = rt::Int::sub(_158, 1usize);
                _162 = _156.cast::<f32>().wrapping_add(_122).cast::<u8>();
                _117 = _162.cast::<f32>().read();
                _127 = rt::Int::add(_6, _11);
                _126 = rt::Int::sub(_127, _10);
                _125 = rt::Int::sub(_126, 1usize);
                _158 = _0.f1;
                _156 = _0.f0;
                _158 = rt::Int::sub(_158, _125);
                _158 = rt::Int::sub(_158, 1usize);
                _162 = _156.cast::<f32>().wrapping_add(_125).cast::<u8>();
                _118 = _162.cast::<f32>().read();
                _129 = rt::Int::add(_6, _11);
                _128 = rt::Int::sub(_129, _10);
                _158 = _0.f1;
                _156 = _0.f0;
                _158 = rt::Int::sub(_158, _128);
                _158 = rt::Int::sub(_158, 1usize);
                _162 = _156.cast::<f32>().wrapping_add(_128).cast::<u8>();
                _119 = _162.cast::<f32>().read();
                _131 = rt::Int::add(_6, _11);
                _132 = rt::Int::sub(_10, 1usize);
                _130 = rt::Int::sub(_131, _132);
                _158 = _0.f1;
                _156 = _0.f0;
                _158 = rt::Int::sub(_158, _130);
                _158 = rt::Int::sub(_158, 1usize);
                _162 = _156.cast::<f32>().wrapping_add(_130).cast::<u8>();
                _120 = _162.cast::<f32>().read();
                'b10: {
                    'l11: loop {
                        _133 = _11 < _7;
                        if _133 {
                            _137 = rt::Int::add(_6, _11);
                            _138 = rt::Int::sub(_10, 2usize);
                            _136 = rt::Int::sub(_137, _138);
                            _158 = _0.f1;
                            _156 = _0.f0;
                            _158 = rt::Int::sub(_158, _136);
                            _158 = rt::Int::sub(_158, 1usize);
                            _162 = _156.cast::<f32>().wrapping_add(_136).cast::<u8>();
                            _134 = _162.cast::<f32>().read();
                            _142 = rt::Int::add(_6, _11);
                            _158 = _0.f1;
                            _156 = _0.f0;
                            _158 = rt::Int::sub(_158, _142);
                            _158 = rt::Int::sub(_158, 1usize);
                            _162 = _156.cast::<f32>().wrapping_add(_142).cast::<u8>();
                            _141 = _162.cast::<f32>().read();
                            _150 = _116.f0;
                            _143 = _150 * _119;
                            _140 = _141 + _143;
                            _145 = _116.f1;
                            _146 = _120 + _118;
                            _144 = _145 * _146;
                            _139 = _140 + _144;
                            _148 = _116.f2;
                            _149 = _134 + _117;
                            _147 = _148 * _149;
                            _135 = _139 + _147;
                            _152 = _2.wrapping_add(rt::pick(32, 48)).cast::<usize>().read();
                            _151 = rt::Int::add(_152, _11);
                            _158 = _0.f1;
                            _156 = _0.f0;
                            _158 = rt::Int::sub(_158, _151);
                            _158 = rt::Int::sub(_158, 1usize);
                            _162 = _156.cast::<f32>().wrapping_add(_151).cast::<u8>();
                            _162.cast::<f32>().write(_135);
                            _153 = _118;
                            _117 = _153;
                            _154 = _119;
                            _118 = _154;
                            _155 = _120;
                            _119 = _155;
                            _120 = _134;
                            _11 = rt::Int::add(_11, 1usize);
                        } else {
                            break 'b10;
                        }
                    }
                }
            }
            _3 = T9_Result::v0(());
        }
        return _3;
    }
    rt::unreachable()
}

/// `comb::filter_into`
pub unsafe fn f4_filter_into(mut _0: T4_RefSlice, mut _1: T7_Comb, mut _2: T8_MutSlice) -> T9_Result {
    let mut _3: *mut u8 = rt::zeroed();
    let mut _4: T9_Result = rt::zeroed();
    let mut _5: usize = rt::zeroed();
    let mut _6: f32 = rt::zeroed();
    let mut _7: bool = rt::zeroed();
    let mut _8: bool = rt::zeroed();
    let mut _9: bool = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: usize = rt::zeroed();
    let mut _12: usize = rt::zeroed();
    let mut _13: usize = rt::zeroed();
    let mut _14: usize = rt::zeroed();
    let mut _15: usize = rt::zeroed();
    let mut _16: usize = rt::zeroed();
    let mut _17: T4_RefSlice = rt::zeroed();
    let mut _18: usize = rt::zeroed();
    let mut _19: T9_Result = rt::zeroed();
    let mut _20: bool = rt::zeroed();
    let mut _21: bool = rt::zeroed();
    let mut _22: f32 = rt::zeroed();
    let mut _23: f32 = rt::zeroed();
    let mut _24: *mut u8 = rt::zeroed();
    let mut _25: usize = rt::zeroed();
    let mut _26: usize = rt::zeroed();
    let mut _27: f32 = rt::zeroed();
    let mut _28: usize = rt::zeroed();
    let mut _29: usize = rt::zeroed();
    let mut _30: usize = rt::zeroed();
    let mut _31: T5_Fade = rt::zeroed();
    let mut _32: T12_generated_5515cc7a453fbe40 = rt::zeroed();
    let mut _33: usize = rt::zeroed();
    let mut _34: usize = rt::zeroed();
    let mut _35: T3_Window = rt::zeroed();
    let mut _36: bool = rt::zeroed();
    let mut _37: bool = rt::zeroed();
    let mut _38: *mut u8 = rt::zeroed();
    let mut _39: T4_RefSlice = rt::zeroed();
    let mut _40: T13_Taps = rt::zeroed();
    let mut _41: T13_Taps = rt::zeroed();
    let mut _42: f32 = rt::zeroed();
    let mut _43: f32 = rt::zeroed();
    let mut _44: f32 = rt::zeroed();
    let mut _45: f32 = rt::zeroed();
    let mut _46: f32 = rt::zeroed();
    let mut _47: T1_Filter = rt::zeroed();
    let mut _48: T1_Filter = rt::zeroed();
    let mut _49: usize = rt::zeroed();
    let mut _50: usize = rt::zeroed();
    let mut _51: usize = rt::zeroed();
    let mut _52: usize = rt::zeroed();
    let mut _53: usize = rt::zeroed();
    let mut _54: usize = rt::zeroed();
    let mut _55: usize = rt::zeroed();
    let mut _56: bool = rt::zeroed();
    let mut _57: usize = rt::zeroed();
    let mut _58: f32 = rt::zeroed();
    let mut _59: f32 = rt::zeroed();
    let mut _60: usize = rt::zeroed();
    let mut _61: f32 = rt::zeroed();
    let mut _62: usize = rt::zeroed();
    let mut _63: usize = rt::zeroed();
    let mut _64: usize = rt::zeroed();
    let mut _65: f32 = rt::zeroed();
    let mut _66: usize = rt::zeroed();
    let mut _67: usize = rt::zeroed();
    let mut _68: f32 = rt::zeroed();
    let mut _69: usize = rt::zeroed();
    let mut _70: f32 = rt::zeroed();
    let mut _71: f32 = rt::zeroed();
    let mut _72: f32 = rt::zeroed();
    let mut _73: f32 = rt::zeroed();
    let mut _74: f32 = rt::zeroed();
    let mut _75: f32 = rt::zeroed();
    let mut _76: usize = rt::zeroed();
    let mut _77: f32 = rt::zeroed();
    let mut _78: f32 = rt::zeroed();
    let mut _79: f32 = rt::zeroed();
    let mut _80: usize = rt::zeroed();
    let mut _81: f32 = rt::zeroed();
    let mut _82: f32 = rt::zeroed();
    let mut _83: f32 = rt::zeroed();
    let mut _84: f32 = rt::zeroed();
    let mut _85: f32 = rt::zeroed();
    let mut _86: usize = rt::zeroed();
    let mut _87: usize = rt::zeroed();
    let mut _88: f32 = rt::zeroed();
    let mut _89: f32 = rt::zeroed();
    let mut _90: f32 = rt::zeroed();
    let mut _91: f32 = rt::zeroed();
    let mut _92: f32 = rt::zeroed();
    let mut _93: usize = rt::zeroed();
    let mut _94: usize = rt::zeroed();
    let mut _95: f32 = rt::zeroed();
    let mut _96: f32 = rt::zeroed();
    let mut _97: f32 = rt::zeroed();
    let mut _98: f32 = rt::zeroed();
    let mut _99: f32 = rt::zeroed();
    let mut _100: f32 = rt::zeroed();
    let mut _101: f32 = rt::zeroed();
    let mut _102: f32 = rt::zeroed();
    let mut _103: f32 = rt::zeroed();
    let mut _104: f32 = rt::zeroed();
    let mut _105: f32 = rt::zeroed();
    let mut _106: f32 = rt::zeroed();
    let mut _107: f32 = rt::zeroed();
    let mut _108: f32 = rt::zeroed();
    let mut _109: f32 = rt::zeroed();
    let mut _110: f32 = rt::zeroed();
    let mut _111: f32 = rt::zeroed();
    let mut _112: usize = rt::zeroed();
    let mut _113: f32 = rt::zeroed();
    let mut _114: f32 = rt::zeroed();
    let mut _115: f32 = rt::zeroed();
    let mut _116: bool = rt::zeroed();
    let mut _117: f32 = rt::zeroed();
    let mut _118: T13_Taps = rt::zeroed();
    let mut _119: f32 = rt::zeroed();
    let mut _120: f32 = rt::zeroed();
    let mut _121: f32 = rt::zeroed();
    let mut _122: f32 = rt::zeroed();
    let mut _123: T1_Filter = rt::zeroed();
    let mut _124: usize = rt::zeroed();
    let mut _125: usize = rt::zeroed();
    let mut _126: usize = rt::zeroed();
    let mut _127: usize = rt::zeroed();
    let mut _128: usize = rt::zeroed();
    let mut _129: usize = rt::zeroed();
    let mut _130: usize = rt::zeroed();
    let mut _131: usize = rt::zeroed();
    let mut _132: usize = rt::zeroed();
    let mut _133: usize = rt::zeroed();
    let mut _134: usize = rt::zeroed();
    let mut _135: bool = rt::zeroed();
    let mut _136: f32 = rt::zeroed();
    let mut _137: f32 = rt::zeroed();
    let mut _138: usize = rt::zeroed();
    let mut _139: usize = rt::zeroed();
    let mut _140: usize = rt::zeroed();
    let mut _141: f32 = rt::zeroed();
    let mut _142: f32 = rt::zeroed();
    let mut _143: f32 = rt::zeroed();
    let mut _144: usize = rt::zeroed();
    let mut _145: f32 = rt::zeroed();
    let mut _146: f32 = rt::zeroed();
    let mut _147: f32 = rt::zeroed();
    let mut _148: f32 = rt::zeroed();
    let mut _149: f32 = rt::zeroed();
    let mut _150: f32 = rt::zeroed();
    let mut _151: f32 = rt::zeroed();
    let mut _152: f32 = rt::zeroed();
    let mut _153: usize = rt::zeroed();
    let mut _154: f32 = rt::zeroed();
    let mut _155: f32 = rt::zeroed();
    let mut _156: f32 = rt::zeroed();
    let mut _157: usize = rt::zeroed();
    let mut _158: bool = rt::zeroed();
    let mut _159: usize = rt::zeroed();
    let mut _160: usize = rt::zeroed();
    let mut _161: f32 = rt::zeroed();
    let mut _162: usize = rt::zeroed();
    let mut _163: usize = rt::zeroed();
    let mut _164: usize = rt::zeroed();
    let mut _165: *mut u8 = rt::zeroed();
    let mut _167: usize = rt::zeroed();
    let mut _168: u32 = rt::zeroed();
    let mut _171: *mut u8 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T7_Comb>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _3.cast::<T7_Comb>().write(_1);
        'b0: {
            'b1: {
                'b2: {
                    'b3: {
                        'b4: {
                            'b5: {
                                _10 = f9_len(_0);
                                _11 = _3.wrapping_add(rt::pick(32, 48)).cast::<usize>().read();
                                _7 = _10 < _11;
                                if _7 {
                                } else {
                                    break 'b5;
                                }
                                break 'b4;
                            }
                            _13 = f9_len(_0);
                            _14 = _3.wrapping_add(rt::pick(32, 48)).cast::<usize>().read();
                            _12 = rt::Int::sub(_13, _14);
                            _15 = _3.wrapping_add(rt::pick(36, 56)).cast::<usize>().read();
                            _8 = _12 < _15;
                            if _8 {
                            } else {
                                break 'b3;
                            }
                        }
                        break 'b2;
                    }
                    _167 = _2.f1;
                    _165 = _2.f0;
                    _17 = T4_RefSlice { f0: _165, f1: _167 };
                    _16 = f9_len(_17);
                    _18 = _3.wrapping_add(rt::pick(36, 56)).cast::<usize>().read();
                    _9 = _16 < _18;
                    if _9 {
                    } else {
                        break 'b1;
                    }
                }
                _19 = T9_Result::v1(());
                return _19;
            }
        }
        _5 = 0usize;
        _6 = f10_new(f32::from_bits(0x0));
        'b6: {
            'b7: {
                'b8: {
                    'b9: {
                        _22 = _3.wrapping_add(rt::pick(4, 8)).cast::<f32>().read();
                        _20 = _22 != _6;
                        if _20 {
                        } else {
                            break 'b9;
                        }
                        break 'b8;
                    }
                    _23 = _3.wrapping_add(rt::pick(16, 24)).cast::<f32>().read();
                    _21 = _23 != _6;
                    if _21 {
                    } else {
                        break 'b7;
                    }
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T5_Fade>::uninit();
                    _24 = (&raw mut storage).cast::<u8>();
                    _31 = _3.cast::<T5_Fade>().read();
                    _24.cast::<T5_Fade>().write(_31);
                    _25 = _3.wrapping_add(rt::pick(32, 48)).cast::<usize>().read();
                    _26 = _3.wrapping_add(rt::pick(36, 56)).cast::<usize>().read();
                    _27 = f10_new(f32::from_bits(0x0));
                    _33 = _24.cast::<usize>().read();
                    _34 = _24.wrapping_add(rt::pick(12, 16)).cast::<usize>().read();
                    _32 = T12_generated_5515cc7a453fbe40 { f0: _33, f1: _34 };
                    _28 = _32.f0;
                    _29 = _32.f1;
                    _30 = 0usize;
                    'b10: {
                        'b11: {
                            _168 = <T2_Option as rt::Enum>::variant(_24.wrapping_add(rt::pick(24, 32)));
                            match _168 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b11;
                                }
                            }
                            _35 = _24.wrapping_add(rt::pick(24, 32)).cast::<T3_Window>().read();
                            _38 = _24;
                            _37 = f11_is_same(_38);
                            _36 = !_37;
                            if _36 {
                            } else {
                                break 'b11;
                            }
                            _39 = _35.f0;
                            _47 = _24.cast::<T1_Filter>().read();
                            _40 = f12_taps(_47);
                            _48 = _24.wrapping_add(rt::pick(12, 16)).cast::<T1_Filter>().read();
                            _41 = f12_taps(_48);
                            _42 = f10_new(f32::from_bits(0x3f800000));
                            _50 = rt::Int::add(_25, 1usize);
                            _49 = rt::Int::sub(_50, _29);
                            _167 = _0.f1;
                            _165 = _0.f0;
                            _167 = rt::Int::sub(_167, _49);
                            _167 = rt::Int::sub(_167, 1usize);
                            _171 = _165.cast::<f32>().wrapping_add(_49).cast::<u8>();
                            _43 = _171.cast::<f32>().read();
                            _51 = rt::Int::sub(_25, _29);
                            _167 = _0.f1;
                            _165 = _0.f0;
                            _167 = rt::Int::sub(_167, _51);
                            _167 = rt::Int::sub(_167, 1usize);
                            _171 = _165.cast::<f32>().wrapping_add(_51).cast::<u8>();
                            _44 = _171.cast::<f32>().read();
                            _53 = rt::Int::sub(_25, _29);
                            _52 = rt::Int::sub(_53, 1usize);
                            _167 = _0.f1;
                            _165 = _0.f0;
                            _167 = rt::Int::sub(_167, _52);
                            _167 = rt::Int::sub(_167, 1usize);
                            _171 = _165.cast::<f32>().wrapping_add(_52).cast::<u8>();
                            _45 = _171.cast::<f32>().read();
                            _55 = rt::Int::sub(_25, _29);
                            _54 = rt::Int::sub(_55, 2usize);
                            _167 = _0.f1;
                            _165 = _0.f0;
                            _167 = rt::Int::sub(_167, _54);
                            _167 = rt::Int::sub(_167, 1usize);
                            _171 = _165.cast::<f32>().wrapping_add(_54).cast::<u8>();
                            _46 = _171.cast::<f32>().read();
                            'b12: {
                                'l13: loop {
                                    _57 = _30;
                                    _56 = _57 < 120usize;
                                    if _56 {
                                        _63 = rt::Int::add(_25, _30);
                                        _64 = rt::Int::sub(_29, 2usize);
                                        _62 = rt::Int::sub(_63, _64);
                                        _167 = _0.f1;
                                        _165 = _0.f0;
                                        _167 = rt::Int::sub(_167, _62);
                                        _167 = rt::Int::sub(_167, 1usize);
                                        _171 = _165.cast::<f32>().wrapping_add(_62).cast::<u8>();
                                        _58 = _171.cast::<f32>().read();
                                        _66 = _30;
                                        _167 = _39.f1;
                                        _165 = _39.f0;
                                        _167 = rt::Int::sub(_167, _66);
                                        _167 = rt::Int::sub(_167, 1usize);
                                        _171 = _165.cast::<f32>().wrapping_add(_66).cast::<u8>();
                                        _65 = _171.cast::<f32>().read();
                                        _67 = _30;
                                        _167 = _39.f1;
                                        _165 = _39.f0;
                                        _167 = rt::Int::sub(_167, _67);
                                        _167 = rt::Int::sub(_167, 1usize);
                                        _171 = _165.cast::<f32>().wrapping_add(_67).cast::<u8>();
                                        _68 = _171.cast::<f32>().read();
                                        _59 = _65 * _68;
                                        _69 = rt::Int::add(_25, _30);
                                        _60 = rt::Int::sub(_69, _28);
                                        _76 = rt::Int::add(_25, _30);
                                        _167 = _0.f1;
                                        _165 = _0.f0;
                                        _167 = rt::Int::sub(_167, _76);
                                        _167 = rt::Int::sub(_167, 1usize);
                                        _171 = _165.cast::<f32>().wrapping_add(_76).cast::<u8>();
                                        _75 = _171.cast::<f32>().read();
                                        _79 = _42 - _59;
                                        _103 = _40.f0;
                                        _78 = _79 * _103;
                                        _80 = _60;
                                        _167 = _0.f1;
                                        _165 = _0.f0;
                                        _167 = rt::Int::sub(_167, _80);
                                        _167 = rt::Int::sub(_167, 1usize);
                                        _171 = _165.cast::<f32>().wrapping_add(_80).cast::<u8>();
                                        _104 = _171.cast::<f32>().read();
                                        _77 = _78 * _104;
                                        _74 = _75 + _77;
                                        _83 = _42 - _59;
                                        _105 = _40.f1;
                                        _82 = _83 * _105;
                                        _86 = rt::Int::add(_60, 1usize);
                                        _167 = _0.f1;
                                        _165 = _0.f0;
                                        _167 = rt::Int::sub(_167, _86);
                                        _167 = rt::Int::sub(_167, 1usize);
                                        _171 = _165.cast::<f32>().wrapping_add(_86).cast::<u8>();
                                        _85 = _171.cast::<f32>().read();
                                        _87 = rt::Int::sub(_60, 1usize);
                                        _167 = _0.f1;
                                        _165 = _0.f0;
                                        _167 = rt::Int::sub(_167, _87);
                                        _167 = rt::Int::sub(_167, 1usize);
                                        _171 = _165.cast::<f32>().wrapping_add(_87).cast::<u8>();
                                        _106 = _171.cast::<f32>().read();
                                        _84 = _85 + _106;
                                        _81 = _82 * _84;
                                        _73 = _74 + _81;
                                        _90 = _42 - _59;
                                        _107 = _40.f2;
                                        _89 = _90 * _107;
                                        _93 = rt::Int::add(_60, 2usize);
                                        _167 = _0.f1;
                                        _165 = _0.f0;
                                        _167 = rt::Int::sub(_167, _93);
                                        _167 = rt::Int::sub(_167, 1usize);
                                        _171 = _165.cast::<f32>().wrapping_add(_93).cast::<u8>();
                                        _92 = _171.cast::<f32>().read();
                                        _94 = rt::Int::sub(_60, 2usize);
                                        _167 = _0.f1;
                                        _165 = _0.f0;
                                        _167 = rt::Int::sub(_167, _94);
                                        _167 = rt::Int::sub(_167, 1usize);
                                        _171 = _165.cast::<f32>().wrapping_add(_94).cast::<u8>();
                                        _108 = _171.cast::<f32>().read();
                                        _91 = _92 + _108;
                                        _88 = _89 * _91;
                                        _72 = _73 + _88;
                                        _109 = _41.f0;
                                        _96 = _59 * _109;
                                        _95 = _96 * _44;
                                        _71 = _72 + _95;
                                        _110 = _41.f1;
                                        _98 = _59 * _110;
                                        _99 = _43 + _45;
                                        _97 = _98 * _99;
                                        _70 = _71 + _97;
                                        _111 = _41.f2;
                                        _101 = _59 * _111;
                                        _102 = _58 + _46;
                                        _100 = _101 * _102;
                                        _61 = _70 + _100;
                                        _112 = _30;
                                        _167 = _2.f1;
                                        _165 = _2.f0;
                                        _167 = rt::Int::sub(_167, _112);
                                        _167 = rt::Int::sub(_167, 1usize);
                                        _171 = _165.cast::<f32>().wrapping_add(_112).cast::<u8>();
                                        _171.cast::<f32>().write(_61);
                                        _113 = _45;
                                        _46 = _113;
                                        _114 = _44;
                                        _45 = _114;
                                        _115 = _43;
                                        _44 = _115;
                                        _43 = _58;
                                        _30 = rt::Int::add(_30, 1usize);
                                    } else {
                                        break 'b12;
                                    }
                                }
                            }
                            break 'b10;
                        }
                    }
                    _117 = _24.wrapping_add(rt::pick(16, 24)).cast::<f32>().read();
                    _116 = _117 != _27;
                    if _116 {
                        _123 = _24.wrapping_add(rt::pick(12, 16)).cast::<T1_Filter>().read();
                        _118 = f12_taps(_123);
                        _126 = rt::Int::add(_25, _30);
                        _125 = rt::Int::sub(_126, _29);
                        _124 = rt::Int::sub(_125, 2usize);
                        _167 = _0.f1;
                        _165 = _0.f0;
                        _167 = rt::Int::sub(_167, _124);
                        _167 = rt::Int::sub(_167, 1usize);
                        _171 = _165.cast::<f32>().wrapping_add(_124).cast::<u8>();
                        _119 = _171.cast::<f32>().read();
                        _129 = rt::Int::add(_25, _30);
                        _128 = rt::Int::sub(_129, _29);
                        _127 = rt::Int::sub(_128, 1usize);
                        _167 = _0.f1;
                        _165 = _0.f0;
                        _167 = rt::Int::sub(_167, _127);
                        _167 = rt::Int::sub(_167, 1usize);
                        _171 = _165.cast::<f32>().wrapping_add(_127).cast::<u8>();
                        _120 = _171.cast::<f32>().read();
                        _131 = rt::Int::add(_25, _30);
                        _130 = rt::Int::sub(_131, _29);
                        _167 = _0.f1;
                        _165 = _0.f0;
                        _167 = rt::Int::sub(_167, _130);
                        _167 = rt::Int::sub(_167, 1usize);
                        _171 = _165.cast::<f32>().wrapping_add(_130).cast::<u8>();
                        _121 = _171.cast::<f32>().read();
                        _133 = rt::Int::add(_25, _30);
                        _134 = rt::Int::sub(_29, 1usize);
                        _132 = rt::Int::sub(_133, _134);
                        _167 = _0.f1;
                        _165 = _0.f0;
                        _167 = rt::Int::sub(_167, _132);
                        _167 = rt::Int::sub(_167, 1usize);
                        _171 = _165.cast::<f32>().wrapping_add(_132).cast::<u8>();
                        _122 = _171.cast::<f32>().read();
                        'b14: {
                            'l15: loop {
                                _135 = _30 < _26;
                                if _135 {
                                    _139 = rt::Int::add(_25, _30);
                                    _140 = rt::Int::sub(_29, 2usize);
                                    _138 = rt::Int::sub(_139, _140);
                                    _167 = _0.f1;
                                    _165 = _0.f0;
                                    _167 = rt::Int::sub(_167, _138);
                                    _167 = rt::Int::sub(_167, 1usize);
                                    _171 = _165.cast::<f32>().wrapping_add(_138).cast::<u8>();
                                    _136 = _171.cast::<f32>().read();
                                    _144 = rt::Int::add(_25, _30);
                                    _167 = _0.f1;
                                    _165 = _0.f0;
                                    _167 = rt::Int::sub(_167, _144);
                                    _167 = rt::Int::sub(_167, 1usize);
                                    _171 = _165.cast::<f32>().wrapping_add(_144).cast::<u8>();
                                    _143 = _171.cast::<f32>().read();
                                    _152 = _118.f0;
                                    _145 = _152 * _121;
                                    _142 = _143 + _145;
                                    _147 = _118.f1;
                                    _148 = _122 + _120;
                                    _146 = _147 * _148;
                                    _141 = _142 + _146;
                                    _150 = _118.f2;
                                    _151 = _136 + _119;
                                    _149 = _150 * _151;
                                    _137 = _141 + _149;
                                    _153 = _30;
                                    _167 = _2.f1;
                                    _165 = _2.f0;
                                    _167 = rt::Int::sub(_167, _153);
                                    _167 = rt::Int::sub(_167, 1usize);
                                    _171 = _165.cast::<f32>().wrapping_add(_153).cast::<u8>();
                                    _171.cast::<f32>().write(_137);
                                    _154 = _120;
                                    _119 = _154;
                                    _155 = _121;
                                    _120 = _155;
                                    _156 = _122;
                                    _121 = _156;
                                    _122 = _136;
                                    _30 = rt::Int::add(_30, 1usize);
                                } else {
                                    break 'b14;
                                }
                            }
                        }
                    }
                    _157 = _30;
                    _5 = _157;
                }
                break 'b6;
            }
        }
        'b16: {
            'l17: loop {
                _159 = _5;
                _160 = _3.wrapping_add(rt::pick(36, 56)).cast::<usize>().read();
                _158 = _159 < _160;
                if _158 {
                    _164 = _3.wrapping_add(rt::pick(32, 48)).cast::<usize>().read();
                    _162 = rt::Int::add(_164, _5);
                    _167 = _0.f1;
                    _165 = _0.f0;
                    _167 = rt::Int::sub(_167, _162);
                    _167 = rt::Int::sub(_167, 1usize);
                    _171 = _165.cast::<f32>().wrapping_add(_162).cast::<u8>();
                    _161 = _171.cast::<f32>().read();
                    _163 = _5;
                    _167 = _2.f1;
                    _165 = _2.f0;
                    _167 = rt::Int::sub(_167, _163);
                    _167 = rt::Int::sub(_167, 1usize);
                    _171 = _165.cast::<f32>().wrapping_add(_163).cast::<u8>();
                    _171.cast::<f32>().write(_161);
                    _5 = rt::Int::add(_5, 1usize);
                } else {
                    break 'b16;
                }
            }
        }
        _4 = T9_Result::v0(());
        return _4;
    }
    rt::unreachable()
}

/// `comb::impl-TryFrom-u8-for-Tapset::try_from`
pub unsafe fn f5_try_from(mut _0: u8) -> T10_Result {
    let mut _1: T10_Result = rt::zeroed();
    let mut _2: u8 = rt::zeroed();
    let mut _3: T0_Tapset = rt::zeroed();
    let mut _4: T0_Tapset = rt::zeroed();
    let mut _5: T0_Tapset = rt::zeroed();
    _2 = _0;
    match _2 as u8 {
        0 => {
            _3 = T0_Tapset::v0();
            _1 = T10_Result::v0(_3);
        }
        1 => {
            _4 = T0_Tapset::v1();
            _1 = T10_Result::v0(_4);
        }
        2 => {
            _5 = T0_Tapset::v2();
            _1 = T10_Result::v0(_5);
        }
        _ => {
            _1 = T10_Result::v1(());
        }
    }
    return _1;
}

/// `comb::impl-From-Tapset-for-u8::from`
pub unsafe fn f6_from(mut _0: T0_Tapset) -> u8 {
    let mut _1: u8 = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    _5 = rt::Enum::variant_of(&_0);
    match _5 as u32 {
        0 => {
            _1 = 0u8;
        }
        1 => {
            _1 = 1u8;
        }
        2 => {
            _1 = 2u8;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `comb::impl-TryFrom-a-MaybeNan-f32-for-Window-a::try_from`
pub unsafe fn f7_try_from(mut _0: T4_RefSlice) -> T11_Result {
    let mut _1: T11_Result = rt::zeroed();
    let mut _2: bool = rt::zeroed();
    let mut _3: usize = rt::zeroed();
    let mut _4: T3_Window = rt::zeroed();
    let mut _5: T4_RefSlice = rt::zeroed();
    let mut _6: *mut u8 = rt::zeroed();
    let mut _8: usize = rt::zeroed();
    _3 = f9_len(_0);
    _2 = _3 == 120usize;
    if _2 {
        _8 = _0.f1;
        _6 = _0.f0;
        _5 = T4_RefSlice { f0: _6, f1: _8 };
        _4 = T3_Window { f0: _5 };
        _1 = T11_Result::v0(_4);
    } else {
        _1 = T11_Result::v1(());
    }
    return _1;
}

/// `core::option::impl-Option-T::is_some<comb::Window>`
pub unsafe fn f8_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _5: u32 = rt::zeroed();
    _5 = <T2_Option as rt::Enum>::variant(_0);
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

/// `core::slice::impl-RefSlice-a-T-3::len<maybe_nan_f32>`
pub unsafe fn f9_len(mut _0: T4_RefSlice) -> usize {
    let mut _1: usize = rt::zeroed();
    _1 = _0.f1;
    return _1;
}

/// `core::num::impl-MaybeNan-f32::new`
pub unsafe fn f10_new(mut _0: f32) -> f32 {
    let mut _1: f32 = rt::zeroed();
    _1 = _0 as f32;
    return _1;
}

/// `comb::impl-Fade::is_same`
pub unsafe fn f11_is_same(mut _0: *mut u8) -> bool {
    let mut _1: bool = rt::zeroed();
    let mut _2: T1_Filter = rt::zeroed();
    let mut _3: T1_Filter = rt::zeroed();
    let mut _4: bool = rt::zeroed();
    let mut _5: bool = rt::zeroed();
    let mut _6: bool = rt::zeroed();
    let mut _7: f32 = rt::zeroed();
    let mut _8: f32 = rt::zeroed();
    let mut _9: usize = rt::zeroed();
    let mut _10: usize = rt::zeroed();
    let mut _11: u8 = rt::zeroed();
    let mut _12: u8 = rt::zeroed();
    let mut _13: T0_Tapset = rt::zeroed();
    let mut _14: T0_Tapset = rt::zeroed();
    _2 = _0.cast::<T1_Filter>().read();
    _3 = _0.wrapping_add(rt::pick(12, 16)).cast::<T1_Filter>().read();
    'b0: {
        'b1: {
            _7 = _2.f1;
            _8 = _3.f1;
            _4 = _7 == _8;
            if _4 {
            } else {
                break 'b1;
            }
            _9 = _2.f0;
            _10 = _3.f0;
            _5 = _9 == _10;
            if _5 {
            } else {
                break 'b1;
            }
            _13 = _2.f2;
            _11 = f6_from(_13);
            _14 = _3.f2;
            _12 = f6_from(_14);
            _6 = _11 == _12;
            if _6 {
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

/// `comb::impl-Filter::taps`
pub unsafe fn f12_taps(mut _0: T1_Filter) -> T13_Taps {
    let mut _1: *mut u8 = rt::zeroed();
    let mut _2: T13_Taps = rt::zeroed();
    let mut _3: f32 = rt::zeroed();
    let mut _4: f32 = rt::zeroed();
    let mut _5: f32 = rt::zeroed();
    let mut _6: T14_generated_2ddfb47c19085556 = rt::zeroed();
    let mut _7: f32 = rt::zeroed();
    let mut _8: f32 = rt::zeroed();
    let mut _9: f32 = rt::zeroed();
    let mut _10: f32 = rt::zeroed();
    let mut _11: f32 = rt::zeroed();
    let mut _12: f32 = rt::zeroed();
    let mut _13: f32 = rt::zeroed();
    let mut _14: f32 = rt::zeroed();
    let mut _15: f32 = rt::zeroed();
    let mut _19: u32 = rt::zeroed();
    {
        let mut storage = core::mem::MaybeUninit::<T1_Filter>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T1_Filter>().write(_0);
        _19 = <T0_Tapset as rt::Enum>::variant(_1.wrapping_add(rt::pick(8, 12)));
        match _19 as u32 {
            0 => {
                _6 = T14_generated_2ddfb47c19085556 { f0: f32::from_bits(0x3e9d0000), f1: f32::from_bits(0x3e5e4000), f2: f32::from_bits(0x3e04c000) };
            }
            1 => {
                _6 = T14_generated_2ddfb47c19085556 { f0: f32::from_bits(0x3eed8000), f1: f32::from_bits(0x3e894000), f2: f32::from_bits(0x0) };
            }
            2 => {
                _6 = T14_generated_2ddfb47c19085556 { f0: f32::from_bits(0x3f4cc000), f1: f32::from_bits(0x3dcd0000), f2: f32::from_bits(0x0) };
            }
            _ => {
                rt::unreachable();
            }
        }
        _3 = _6.f0;
        _4 = _6.f1;
        _5 = _6.f2;
        _8 = _1.wrapping_add(rt::pick(4, 8)).cast::<f32>().read();
        _9 = f10_new(_3);
        _7 = _8 * _9;
        _11 = _1.wrapping_add(rt::pick(4, 8)).cast::<f32>().read();
        _12 = f10_new(_4);
        _10 = _11 * _12;
        _14 = _1.wrapping_add(rt::pick(4, 8)).cast::<f32>().read();
        _15 = f10_new(_5);
        _13 = _14 * _15;
        _2 = T13_Taps { f0: _7, f1: _10, f2: _13 };
        return _2;
    }
    rt::unreachable()
}

