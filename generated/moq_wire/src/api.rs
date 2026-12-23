// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

/// `moq_wire::lite`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn lite(a0: u8, a1: u8, a2: &[u8]) -> Option<Decoded> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T1_Option = mir::f0_lite(a0, a1, T0_RefSlice { f1: a2.len(), f0: a2.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Decoded(core::cell::UnsafeCell::new(rt::field::<_, T2_Decoded>(&it, 1, rt::pick(4, 8))), core::marker::PhantomData)) } } }
}

/// `moq_wire::ietf`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn ietf(a0: u8, a1: u8, a2: &[u8]) -> Option<Decoded> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T1_Option = mir::f1_ietf(a0, a1, T0_RefSlice { f1: a2.len(), f0: a2.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Decoded(core::cell::UnsafeCell::new(rt::field::<_, T2_Decoded>(&it, 1, rt::pick(4, 8))), core::marker::PhantomData)) } } }
}

/// `moq_wire::clock`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn clock(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f2_clock(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_wire::ledger`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn ledger(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f3_ledger(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_wire::paths`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn paths(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f4_paths(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_wire::times`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn times(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f5_times(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_wire::codes`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn codes(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f6_codes(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_wire::objects`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn objects(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f7_objects(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_wire::options`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn options(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f8_options(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_wire::ranges`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn ranges(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f9_ranges(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_wire::requests`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn requests(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f10_requests(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_wire::adverts`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn adverts(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f11_adverts(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_wire::sessions`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn sessions(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f12_sessions(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_wire::announces`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn announces(a0: u8, a1: &[u8]) -> Option<Trace> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T8_Option = mir::f13_announces(a0, T0_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Trace(core::cell::UnsafeCell::new(rt::field::<_, T7_Trace>(&it, 1, 0)), core::marker::PhantomData)) } } }
}

/// `moq_wire::lite_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn lite_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f14_lite_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_wire::ietf_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn ietf_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f15_ietf_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_wire::clock_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn clock_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f16_clock_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_wire::ledger_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn ledger_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f17_ledger_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_wire::paths_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn paths_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f18_paths_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_wire::times_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn times_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f19_times_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_wire::codes_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn codes_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f20_codes_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_wire::objects_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn objects_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f21_objects_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_wire::options_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn options_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f22_options_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_wire::ranges_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn ranges_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f23_ranges_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_wire::requests_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn requests_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f24_requests_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_wire::adverts_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn adverts_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f25_adverts_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_wire::sessions_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn sessions_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f26_sessions_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_wire::announces_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn announces_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f27_announces_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

impl Decoded {
/// `moq_wire::impl-Decoded::consumed`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn consumed(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f28_consumed(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Decoded {
/// `moq_wire::impl-Decoded::written`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn written(&self) -> Option<&[u8]> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T9_Option = mir::f29_written(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it = rt::field::<_, T0_RefSlice>(&it, 1, 0); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) }) } } }
}
}

impl Trace {
/// `moq_wire::impl-Trace::bytes`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn bytes(&self) -> &[u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f30_bytes(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

/// `moq_wire::Decoded`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Decoded(core::cell::UnsafeCell<mir::T2_Decoded>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Decoded {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f31_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Decoded {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Decoded {}

/// `moq_wire::Trace`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Trace(core::cell::UnsafeCell<mir::T7_Trace>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Trace {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f32_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Trace {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Trace {}
