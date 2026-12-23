// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

impl<'a> Units<'a> {
/// `kodecs_h265::nal::impl-Units-a::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: &'a [u8]) -> Units<'a> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Units(mir::f0_new(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }), core::marker::PhantomData) }
}
}

impl<'a> Units<'a> {
/// `kodecs_h265::nal::impl-Units-a::next`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn next(&mut self, a0: usize) -> Result<Option<Nalu<'a>>, ParseError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T2_Result = mir::f1_next(core::ptr::from_mut(self).cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => Ok({ let it: T3_Option = rt::field::<_, T3_Option>(&it, 0, rt::pick(4, 8)); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Nalu(rt::field::<_, T4_Nalu>(&it, 1, 0), core::marker::PhantomData)) } }), _ => Err(ParseError__from_mir(rt::field::<_, T5_ParseError>(&it, 1, 0))) } } }
}
}

impl<'a> Nalu<'a> {
/// `kodecs_h265::nal::impl-Nalu-a::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: &'a [u8], a1: usize) -> Result<Nalu<'a>, ParseError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T7_Result = mir::f2_new(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1); match rt::Enum::variant_of(&it) { 0 => Ok(Nalu(rt::field::<_, T4_Nalu>(&it, 0, rt::pick(4, 8)), core::marker::PhantomData)), _ => Err(ParseError__from_mir(rt::field::<_, T5_ParseError>(&it, 1, 0))) } } }
}
}

impl<'a> Nalu<'a> {
/// `kodecs_h265::nal::impl-Nalu-a::kind`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn kind(&self) -> u8 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f3_kind(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl<'a> Nalu<'a> {
/// `kodecs_h265::nal::impl-Nalu-a::layer`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn layer(&self) -> u8 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f4_layer(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl<'a> Nalu<'a> {
/// `kodecs_h265::nal::impl-Nalu-a::temporal_id`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn temporal_id(&self) -> u8 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f5_temporal_id(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl<'a> Nalu<'a> {
/// `kodecs_h265::nal::impl-Nalu-a::data`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn data(&self) -> &'a [u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f6_data(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

impl Parser {
/// `kodecs_h265::parser::impl-Parser::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: usize) -> Parser {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Parser(core::cell::UnsafeCell::new(mir::f7_new(a0)), core::marker::PhantomData) }
}
}

impl Parser {
/// `kodecs_h265::parser::impl-Parser::parse_vps`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn parse_vps(&mut self, a0: &Nalu<'_>) -> Result<u8, ParseError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T35_Result = mir::f8_parse_vps(core::ptr::from_mut(self).cast::<u8>(), core::ptr::from_ref(a0).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, u8>(&it, 0, 1)), _ => Err(ParseError__from_mir(rt::field::<_, T5_ParseError>(&it, 1, 0))) } } }
}
}

impl Parser {
/// `kodecs_h265::parser::impl-Parser::parse_sps`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn parse_sps(&mut self, a0: &Nalu<'_>) -> Result<u8, ParseError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T35_Result = mir::f9_parse_sps(core::ptr::from_mut(self).cast::<u8>(), core::ptr::from_ref(a0).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, u8>(&it, 0, 1)), _ => Err(ParseError__from_mir(rt::field::<_, T5_ParseError>(&it, 1, 0))) } } }
}
}

impl Parser {
/// `kodecs_h265::parser::impl-Parser::parse_pps`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn parse_pps(&mut self, a0: &Nalu<'_>) -> Result<u8, ParseError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T35_Result = mir::f10_parse_pps(core::ptr::from_mut(self).cast::<u8>(), core::ptr::from_ref(a0).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, u8>(&it, 0, 1)), _ => Err(ParseError__from_mir(rt::field::<_, T5_ParseError>(&it, 1, 0))) } } }
}
}

impl Parser {
/// `kodecs_h265::parser::impl-Parser::parse_slice`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn parse_slice(&mut self, a0: &Nalu<'_>) -> Result<SliceHeader, ParseError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T36_Result = mir::f11_parse_slice(core::ptr::from_mut(self).cast::<u8>(), core::ptr::from_ref(a0).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => Ok(SliceHeader(core::cell::UnsafeCell::new(rt::field::<_, T37_SliceHeader>(&it, 0, 0)), core::marker::PhantomData)), _ => Err(ParseError__from_mir(rt::field::<_, T5_ParseError>(&it, 1, 8))) } } }
}
}

impl Parser {
/// `kodecs_h265::parser::impl-Parser::vps`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn vps(&self, a0: u8) -> Option<&Vps> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T53_Option = mir::f12_vps(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(&*rt::field::<_, *mut u8>(&it, 1, 0).cast::<Vps>()) } } }
}
}

impl Parser {
/// `kodecs_h265::parser::impl-Parser::sps`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn sps(&self, a0: u8) -> Option<&Sps> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T53_Option = mir::f13_sps(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(&*rt::field::<_, *mut u8>(&it, 1, 0).cast::<Sps>()) } } }
}
}

impl Parser {
/// `kodecs_h265::parser::impl-Parser::pps`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn pps(&self, a0: u8) -> Option<&Pps> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T53_Option = mir::f14_pps(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(&*rt::field::<_, *mut u8>(&it, 1, 0).cast::<Pps>()) } } }
}
}

impl Vps {
/// `kodecs_h265::vps::impl-Vps::put`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn put(&self, a0: &mut Trace) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f15_put(core::ptr::from_ref(self).cast_mut().cast::<u8>(), core::ptr::from_mut(a0).cast::<u8>()) }
}
}

impl Sps {
/// `kodecs_h265::sps::impl-Sps::put`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn put(&self, a0: &mut Trace) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f16_put(core::ptr::from_ref(self).cast_mut().cast::<u8>(), core::ptr::from_mut(a0).cast::<u8>()) }
}
}

impl Pps {
/// `kodecs_h265::pps::impl-Pps::put`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn put(&self, a0: &mut Trace) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f17_put(core::ptr::from_ref(self).cast_mut().cast::<u8>(), core::ptr::from_mut(a0).cast::<u8>()) }
}
}

impl SliceHeader {
/// `kodecs_h265::slice::impl-SliceHeader::is_dependent`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_dependent(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f18_is_dependent(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl SliceHeader {
/// `kodecs_h265::slice::impl-SliceHeader::inherit`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn inherit(&mut self, a0: &SliceHeader) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f19_inherit(core::ptr::from_mut(self).cast::<u8>(), core::ptr::from_ref(a0).cast_mut().cast::<u8>()) }
}
}

impl SliceHeader {
/// `kodecs_h265::slice::impl-SliceHeader::put`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn put(&self, a0: &mut Trace) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f20_put(core::ptr::from_ref(self).cast_mut().cast::<u8>(), core::ptr::from_mut(a0).cast::<u8>()) }
}
}

impl Trace {
/// `kodecs_h265::trace::impl-Trace::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f21_new()), core::marker::PhantomData) }
}
}

impl Trace {
/// `kodecs_h265::trace::impl-Trace::bytes`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn bytes(&self) -> &[u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f22_bytes(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

/// `kodecs_h265::cases::stream`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn stream(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f23_stream(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `kodecs_h265::cases::stream_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn stream_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f24_stream_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `kodecs_h265::nal::Units`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Units<'a>(mir::T1_Units, core::marker::PhantomData<(*mut (), fn(&'a ()) -> &'a (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Send for Units<'a> {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Sync for Units<'a> {}

/// `kodecs_h265::nal::Nalu`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Nalu<'a>(mir::T4_Nalu, core::marker::PhantomData<(*mut (), fn(&'a ()) -> &'a (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Send for Nalu<'a> {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Sync for Nalu<'a> {}

/// `kodecs_h265::error::ParseError`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum ParseError {
    Eof,
    Golomb,
    Range(i64, i64, i64),
    Fit(i64),
    Invalid(&'static str),
    Unsupported(&'static str),
    NalType(u8),
    MissingSps(u8),
    MissingPps(u8),
    Budget,
    Level,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn ParseError__into_mir(it: ParseError) -> mir::T5_ParseError {
    match it {
        ParseError::Eof => T5_ParseError::v0(),
        ParseError::Golomb => T5_ParseError::v1(),
        ParseError::Range(f0, f1, f2) => T5_ParseError::v2(f0, f1, f2),
        ParseError::Fit(f0) => T5_ParseError::v3(f0),
        ParseError::Invalid(f0) => T5_ParseError::v4(T6_RefStr { f0: T0_RefSlice { f1: f0.len(), f0: f0.as_ptr().cast_mut() } }),
        ParseError::Unsupported(f0) => T5_ParseError::v5(T6_RefStr { f0: T0_RefSlice { f1: f0.len(), f0: f0.as_ptr().cast_mut() } }),
        ParseError::NalType(f0) => T5_ParseError::v6(f0),
        ParseError::MissingSps(f0) => T5_ParseError::v7(f0),
        ParseError::MissingPps(f0) => T5_ParseError::v8(f0),
        ParseError::Budget => T5_ParseError::v9(),
        ParseError::Level => T5_ParseError::v10(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn ParseError__from_mir(it: mir::T5_ParseError) -> ParseError {
    match rt::Enum::variant_of(&it) {
        0 => ParseError::Eof,
        1 => ParseError::Golomb,
        2 => ParseError::Range(rt::field::<_, i64>(&it, 2, 8), rt::field::<_, i64>(&it, 2, 16), rt::field::<_, i64>(&it, 2, 24)),
        3 => ParseError::Fit(rt::field::<_, i64>(&it, 3, 8)),
        4 => ParseError::Invalid({ let it = rt::field::<_, T6_RefStr>(&it, 4, rt::pick(4, 8)).f0; core::str::from_utf8_unchecked(core::slice::from_raw_parts(it.f0, it.f1)) }),
        5 => ParseError::Unsupported({ let it = rt::field::<_, T6_RefStr>(&it, 5, rt::pick(4, 8)).f0; core::str::from_utf8_unchecked(core::slice::from_raw_parts(it.f0, it.f1)) }),
        6 => ParseError::NalType(rt::field::<_, u8>(&it, 6, 1)),
        7 => ParseError::MissingSps(rt::field::<_, u8>(&it, 7, 1)),
        8 => ParseError::MissingPps(rt::field::<_, u8>(&it, 8, 1)),
        9 => ParseError::Budget,
        10 => ParseError::Level,
        _ => rt::unreachable(),
    }
}

/// `kodecs_h265::parser::Parser`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Parser(core::cell::UnsafeCell<mir::T8_Parser>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Parser {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f25_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Parser {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Parser {}

/// `kodecs_h265::slice::SliceHeader`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct SliceHeader(core::cell::UnsafeCell<mir::T37_SliceHeader>, core::marker::PhantomData<(*mut (),)>);

impl Drop for SliceHeader {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f26_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for SliceHeader {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for SliceHeader {}

/// `kodecs_h265::vps::Vps`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Vps(core::cell::UnsafeCell<mir::T57_Vps>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Vps {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f27_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Vps {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Vps {}

/// `kodecs_h265::sps::Sps`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Sps(core::cell::UnsafeCell<mir::T65_Sps>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Sps {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f28_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Sps {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Sps {}

/// `kodecs_h265::pps::Pps`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Pps(core::cell::UnsafeCell<mir::T89_Pps>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Pps {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f29_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Pps {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Pps {}

/// `kodecs_h265::trace::Trace`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Trace(core::cell::UnsafeCell<mir::T54_Trace>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Trace {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f30_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Trace {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Trace {}
