// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

/// `moq_wire::lite`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn lite(a0: u8, a1: u8, a2: &[u8]) -> Option<Decoded> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T1_Option = mir::f0_lite(a0, a1, T0_RefSlice { f1: a2.len(), f0: a2.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Decoded(core::cell::UnsafeCell::new(rt::field::<_, T2_Decoded>(&it, 1, rt::pick(4, 8))), core::marker::PhantomData)) } } }
}

/// `moq_wire::ietf`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn ietf(a0: u8, a1: u8, a2: &[u8]) -> Option<Decoded> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T1_Option = mir::f1_ietf(a0, a1, T0_RefSlice { f1: a2.len(), f0: a2.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Decoded(core::cell::UnsafeCell::new(rt::field::<_, T2_Decoded>(&it, 1, rt::pick(4, 8))), core::marker::PhantomData)) } } }
}

/// `moq_wire::lite_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn lite_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f2_lite_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_wire::ietf_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn ietf_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f3_ietf_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

impl Decoded {
/// `moq_wire::impl-Decoded::consumed`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn consumed(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f4_consumed(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Decoded {
/// `moq_wire::impl-Decoded::written`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn written(&self) -> Option<&[u8]> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T7_Option = mir::f5_written(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it = rt::field::<_, T0_RefSlice>(&it, 1, 0); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) }) } } }
}
}

/// `moq_wire::Decoded`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Decoded(core::cell::UnsafeCell<mir::T2_Decoded>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Decoded {
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f6_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Decoded {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Decoded {}
