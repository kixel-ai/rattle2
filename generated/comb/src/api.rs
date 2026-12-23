// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

/// `comb::filter`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn filter(a0: usize, a1: f32, a2: Tapset) -> Filter {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Filter(mir::f0_filter(a0, a1, Tapset__into_mir(a2)), core::marker::PhantomData) }
}

/// `comb::fade`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn fade<'a>(a0: Filter, a1: Filter, a2: Option<Window<'a>>) -> Fade<'a> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Fade(mir::f1_fade(a0.0, a1.0, match a2 { None => T2_Option::v0(), Some(it) => T2_Option::v1(it.0) }), core::marker::PhantomData) }
}

/// `comb::comb`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn comb<'a>(a0: Fade<'a>, a1: usize, a2: usize) -> Option<Comb<'a>> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T6_Option = mir::f2_comb(a0.0, a1, a2); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Comb(rt::field::<_, T7_Comb>(&it, 1, 0), core::marker::PhantomData)) } } }
}

/// `comb::filter_in_place`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn filter_in_place(a0: &mut [f32], a1: Comb<'_>) -> Result<(), ()> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T9_Result = mir::f3_filter_in_place(T8_MutSlice { f1: a0.len(), f0: a0.as_mut_ptr().cast() }, a1.0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 1)), _ => Err(rt::field::<_, ()>(&it, 1, 1)) } } }
}

/// `comb::filter_into`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn filter_into(a0: &[f32], a1: Comb<'_>, a2: &mut [f32]) -> Result<(), ()> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T9_Result = mir::f4_filter_into(T4_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1.0, T8_MutSlice { f1: a2.len(), f0: a2.as_mut_ptr().cast() }); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 1)), _ => Err(rt::field::<_, ()>(&it, 1, 1)) } } }
}

/// `comb::Tapset`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Tapset {
    Wide,
    Middle,
    Narrow,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Tapset__into_mir(it: Tapset) -> mir::T0_Tapset {
    match it {
        Tapset::Wide => T0_Tapset::v0(),
        Tapset::Middle => T0_Tapset::v1(),
        Tapset::Narrow => T0_Tapset::v2(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Tapset__from_mir(it: mir::T0_Tapset) -> Tapset {
    match rt::Enum::variant_of(&it) {
        0 => Tapset::Wide,
        1 => Tapset::Middle,
        2 => Tapset::Narrow,
        _ => rt::unreachable(),
    }
}

impl TryFrom<u8> for Tapset {
    type Error = ();

    #[inline]
    fn try_from(value: u8) -> Result<Tapset, ()> {
        // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
        unsafe { { let it: T10_Result = mir::f5_try_from(value); match rt::Enum::variant_of(&it) { 0 => Ok(Tapset__from_mir(rt::field::<_, T0_Tapset>(&it, 0, 0))), _ => Err(rt::field::<_, ()>(&it, 1, 0)) } } }
    }
}

impl From<Tapset> for u8 {
    #[inline]
    fn from(value: Tapset) -> u8 {
        // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
        unsafe { mir::f6_from(Tapset__into_mir(value)) }
    }
}

/// `comb::Filter`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Filter(mir::T1_Filter, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Filter {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Filter {}

/// `comb::Window`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Window<'a>(mir::T3_Window, core::marker::PhantomData<(*mut (), fn(&'a ()) -> &'a (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Send for Window<'a> {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Sync for Window<'a> {}

impl<'a> TryFrom<&'a [f32]> for Window<'a> {
    type Error = ();

    #[inline]
    fn try_from(value: &'a [f32]) -> Result<Window<'a>, ()> {
        // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
        unsafe { { let it: T11_Result = mir::f7_try_from(T4_RefSlice { f1: value.len(), f0: value.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => Ok(Window(rt::field::<_, T3_Window>(&it, 0, 0), core::marker::PhantomData)), _ => Err(rt::field::<_, ()>(&it, 1, 0)) } } }
    }
}

/// `comb::Fade`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Fade<'a>(mir::T5_Fade, core::marker::PhantomData<(*mut (), fn(&'a ()) -> &'a (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Send for Fade<'a> {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Sync for Fade<'a> {}

/// `comb::Comb`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Comb<'a>(mir::T7_Comb, core::marker::PhantomData<(*mut (), fn(&'a ()) -> &'a (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Send for Comb<'a> {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Sync for Comb<'a> {}
