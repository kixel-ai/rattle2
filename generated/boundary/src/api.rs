// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

/// `boundary::mask`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn mask(a0: Column) -> u8 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f0_mask(a0.0) }
}

/// `boundary::remaining`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn remaining(a0: u64, a1: u64, a2: u64) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f1_remaining(a0, a1, a2) }
}

/// `boundary::count_if`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn count_if(a0: &[u8], a1: &mut dyn FnMut(u8) -> bool) -> usize {
    let mut a1 = a1;
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f2_count_if(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, T2_MutDyn { f0: (&raw mut a1).cast(), f1: rt::table_for::<&mut dyn FnMut(u8) -> bool, 4294967295>() }) }
}

/// `boundary::deposit`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn deposit(a0: u64) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f3_deposit(a0) }
}

/// `boundary::first_digit`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn first_digit(a0: &str) -> Option<u32> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T4_Option = mir::f4_first_digit(T3_RefStr { f0: T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut() } }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u32>(&it, 1, 4)) } } }
}

/// `boundary::reverse`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn reverse(a0: &mut [u8]) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f5_reverse(T5_MutSlice { f1: a0.len(), f0: a0.as_mut_ptr().cast() }) }
}

/// `boundary::operators`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn operators(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f6_operators(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::zoo`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn zoo(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f7_zoo(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::levels`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn levels(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f8_levels(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::count_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn count_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f9_count_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::deposit_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn deposit_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f10_deposit_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::digit_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn digit_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f11_digit_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::mask_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn mask_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f12_mask_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::remaining_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn remaining_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f13_remaining_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::reverse_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn reverse_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f14_reverse_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::Column`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
pub struct Column(mir::T0_Column, core::marker::PhantomData<(*mut (),)>);

impl TryFrom<u32> for Column {
    type Error = ();

    fn try_from(value: u32) -> Result<Column, ()> {
        // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
        unsafe { { let it: T6_Result = mir::f15_try_from(value); match rt::Enum::variant_of(&it) { 0 => Ok(Column(rt::field::<_, T0_Column>(&it, 0, 4), core::marker::PhantomData)), _ => Err(rt::field::<_, ()>(&it, 1, 4)) } } }
    }
}

impl From<Column> for u32 {
    fn from(value: Column) -> u32 {
        // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
        unsafe { mir::f16_from(value.0) }
    }
}
