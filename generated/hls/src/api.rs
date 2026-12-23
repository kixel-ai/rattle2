// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

impl Cursor {
/// `hls::export::impl-Cursor::bandwidth`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn bandwidth(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f0_bandwidth(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Cursor {
/// `hls::export::impl-Cursor::demand`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn demand(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f1_demand(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Cursor {
/// `hls::export::impl-Cursor::expire`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn expire(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f2_expire(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Cursor {
/// `hls::export::impl-Cursor::list`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn list(&self, a0: u64, a1: bool) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f3_list(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0, a1) }
}
}

impl Cursor {
/// `hls::export::impl-Cursor::release`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn release(&self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f4_release(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Cursor {
/// `hls::export::impl-Cursor::snapshot`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn snapshot(&self) -> Snapshot {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Snapshot(core::cell::UnsafeCell::new(mir::f5_snapshot(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Exporter {
/// `hls::export::impl-Exporter::configure`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn configure(&self, a0: u64, a1: u64, a2: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f6_configure(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0, a1, a2) }
}
}

impl Exporter {
/// `hls::export::impl-Exporter::cursor`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn cursor(&self, a0: u64) -> Option<Cursor> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T4_Option = mir::f7_cursor(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Cursor(core::cell::UnsafeCell::new(rt::field::<_, T5_Cursor>(&it, 1, 0)), core::marker::PhantomData)) } } }
}
}

impl Exporter {
/// `hls::export::impl-Exporter::cut`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn cut(&self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f8_cut(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Exporter {
/// `hls::export::impl-Exporter::fail`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn fail(&self, a0: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f9_fail(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Exporter {
/// `hls::export::impl-Exporter::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: usize) -> Exporter {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Exporter(core::cell::UnsafeCell::new(mir::f10_new(a0)), core::marker::PhantomData) }
}
}

impl Exporter {
/// `hls::export::impl-Exporter::refresh`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn refresh(&self, a0: u64, a1: u64, a2: u64) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f11_refresh(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0, a1, a2) }
}
}

impl Exporter {
/// `hls::export::impl-Exporter::remove`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn remove(&self, a0: u64) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f12_remove(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Exporter {
/// `hls::export::impl-Exporter::set_generation`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn set_generation(&self, a0: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f13_set_generation(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Exporter {
/// `hls::export::impl-Exporter::snapshot`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn snapshot(&self) -> Snapshot {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Snapshot(core::cell::UnsafeCell::new(mir::f14_snapshot(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Snapshot {
/// `hls::export::impl-Snapshot::words`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn words(&self) -> &[u64] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f15_words(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u64>(), it.f1) } }
}
}

/// `hls::cases::hls_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn hls_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f16_hls_cases(T17_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `hls::export::Cursor`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Cursor(core::cell::UnsafeCell<mir::T5_Cursor>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Cursor {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f17_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Cursor {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Cursor {}

/// `hls::export::Snapshot`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Snapshot(core::cell::UnsafeCell<mir::T0_Snapshot>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Snapshot {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f18_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Snapshot {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Snapshot {}

/// `hls::export::Exporter`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Exporter(core::cell::UnsafeCell<mir::T7_Exporter>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Exporter {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f19_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Exporter {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Exporter {}
