// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

/// `rangemap::cases::before_mut_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn before_mut_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f0_before_mut_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `rangemap::cases::rangemap_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn rangemap_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f1_rangemap_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

impl Keys {
/// `rangemap::export::impl-Keys::contains`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn contains(&self, a0: u64) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f2_contains(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Keys {
/// `rangemap::export::impl-Keys::insert`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn insert(&mut self, a0: u64, a1: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f3_insert(core::ptr::from_mut(self).cast::<u8>(), a0, a1) }
}
}

impl Keys {
/// `rangemap::export::impl-Keys::last_from`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn last_from(&self, a0: u64) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T1_Option = mir::f4_last_from(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Keys {
/// `rangemap::export::impl-Keys::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn len(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f5_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Keys {
/// `rangemap::export::impl-Keys::missing`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn missing(&self, a0: u64, a1: u64) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T1_Option = mir::f6_missing(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0, a1); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Keys {
/// `rangemap::export::impl-Keys::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn new() -> Keys {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Keys(core::cell::UnsafeCell::new(mir::f7_new()), core::marker::PhantomData) }
}
}

impl Keys {
/// `rangemap::export::impl-Keys::overlaps`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn overlaps(&self, a0: u64, a1: u64) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f8_overlaps(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0, a1) }
}
}

impl Keys {
/// `rangemap::export::impl-Keys::remove`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn remove(&mut self, a0: u64, a1: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f9_remove(core::ptr::from_mut(self).cast::<u8>(), a0, a1) }
}
}

/// `rangemap::export::Keys`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Keys(core::cell::UnsafeCell<mir::T2_Keys>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Keys {
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f10_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Keys {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Keys {}
