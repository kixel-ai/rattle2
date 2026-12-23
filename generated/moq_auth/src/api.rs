// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

/// `moq_auth::claims`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn claims(a0: &[u8]) -> Answer {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Answer(core::cell::UnsafeCell::new(mir::f0_claims(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_auth::text`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn text(a0: &[u8]) -> Answer {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Answer(core::cell::UnsafeCell::new(mir::f1_text(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_auth::grant`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn grant(a0: &[u8]) -> Answer {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Answer(core::cell::UnsafeCell::new(mir::f2_grant(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_auth::wire`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn wire(a0: &[u8]) -> Answer {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Answer(core::cell::UnsafeCell::new(mir::f3_wire(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_auth::lease`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn lease(a0: &[u8]) -> Answer {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Answer(core::cell::UnsafeCell::new(mir::f4_lease(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_auth::claims_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn claims_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f5_claims_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_auth::text_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn text_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f6_text_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_auth::grant_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn grant_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f7_grant_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_auth::wire_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn wire_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f8_wire_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_auth::lease_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn lease_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f9_lease_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

impl Answer {
/// `moq_auth::impl-Answer::bytes`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn bytes(&self) -> &[u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f10_bytes(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

/// `moq_auth::Answer`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Answer(core::cell::UnsafeCell<mir::T1_Answer>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Answer {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f11_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Answer {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Answer {}
