// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

/// `moq_route::mesh`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn mesh(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f0_mesh(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_route::hub`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn hub(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f1_hub(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_route::drain`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn drain(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f2_drain(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_route::tree`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn tree(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f3_tree(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_route::moved`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn moved(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f4_moved(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_route::mesh_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn mesh_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f5_mesh_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_route::hub_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn hub_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f6_hub_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_route::drain_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn drain_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f7_drain_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_route::tree_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn tree_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f8_tree_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_route::moved_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn moved_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f9_moved_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

impl Trace {
/// `moq_route::impl-Trace::bytes`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn bytes(&self) -> &[u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f10_bytes(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

/// `moq_route::Trace`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Trace(core::cell::UnsafeCell<mir::T1_Trace>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Trace {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f11_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Trace {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Trace {}
