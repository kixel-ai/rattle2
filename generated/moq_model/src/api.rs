// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

/// `moq_model::bound`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn bound(a0: u64) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f0_bound(a0) }
}

/// `moq_model::strip`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn strip(a0: Vec<u8>) -> Option<Vec<u8>> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T3_Option = mir::f1_strip({ let (block, capacity, len) = rt::vec_parts(a0); T0_Vec { f0: T1_Header { f0: block, f1: capacity, f2: len }, f1: T2_Global {} } }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it = rt::field::<_, T0_Vec>(&it, 1, 0).f0; rt::vec_from(it.f0, it.f1, it.f2) }) } } }
}

impl Inflated {
/// `moq_model::impl-Inflated::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: usize) -> Inflated {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Inflated(core::cell::UnsafeCell::new(mir::f2_new(a0)), core::marker::PhantomData) }
}
}

impl Inflated {
/// `moq_model::impl-Inflated::written`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn written(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f3_written(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Inflated {
/// `moq_model::impl-Inflated::spare`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn spare(&mut self) -> Option<&mut [u8]> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T8_Option = mir::f4_spare(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it = rt::field::<_, T9_MutSlice>(&it, 1, 0); core::slice::from_raw_parts_mut(it.f0.cast::<u8>(), it.f1) }) } } }
}
}

impl Inflated {
/// `moq_model::impl-Inflated::advance`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn advance(&mut self, a0: usize, a1: usize, a2: usize, a3: bool) -> Step {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Step__from_mir(mir::f5_advance(core::ptr::from_mut(self).cast::<u8>(), a0, a1, a2, a3)) }
}
}

impl Inflated {
/// `moq_model::impl-Inflated::finish`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn finish(self) -> Option<Segments> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T11_Option = mir::f6_finish(core::mem::ManuallyDrop::new(self).0.get().read()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Segments(core::cell::UnsafeCell::new(rt::field::<_, T12_Segments>(&it, 1, 0)), core::marker::PhantomData)) } } }
}
}

impl Segments {
/// `moq_model::impl-Segments::next`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn next(&mut self) -> Option<Vec<u8>> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T3_Option = mir::f7_next(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it = rt::field::<_, T0_Vec>(&it, 1, 0).f0; rt::vec_from(it.f0, it.f1, it.f2) }) } } }
}
}

impl PeerMap {
/// `moq_model::impl-PeerMap::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: u64) -> PeerMap {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { PeerMap(core::cell::UnsafeCell::new(mir::f8_new(a0, a1)), core::marker::PhantomData) }
}
}

impl PeerMap {
/// `moq_model::impl-PeerMap::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn len(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f9_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl PeerMap {
/// `moq_model::impl-PeerMap::insert`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn insert(&mut self, a0: &[u8], a1: u64) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T32_Option = mir::f10_insert(core::ptr::from_mut(self).cast::<u8>(), T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl PeerMap {
/// `moq_model::impl-PeerMap::get`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn get(&self, a0: &[u8]) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T32_Option = mir::f11_get(core::ptr::from_ref(self).cast_mut().cast::<u8>(), T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl PeerMap {
/// `moq_model::impl-PeerMap::remove`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn remove(&mut self, a0: &[u8]) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T32_Option = mir::f12_remove(core::ptr::from_mut(self).cast::<u8>(), T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl PeerMap {
/// `moq_model::impl-PeerMap::pop`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn pop(&mut self) -> Option<Vec<u8>> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T3_Option = mir::f13_pop(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it = rt::field::<_, T0_Vec>(&it, 1, 0).f0; rt::vec_from(it.f0, it.f1, it.f2) }) } } }
}
}

/// `moq_model::hashed`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn hashed(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f14_hashed(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_model::sorted`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn sorted(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f15_sorted(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_model::delivered`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn delivered(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f16_delivered(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_model::skips`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn skips(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f17_skips(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_model::record`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn record(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f18_record(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_model::expiry`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn expiry(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f19_expiry(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_model::pace`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn pace(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f20_pace(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `moq_model::hashed_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn hashed_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f21_hashed_cases(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_model::sorted_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn sorted_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f22_sorted_cases(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_model::delivered_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn delivered_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f23_delivered_cases(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_model::skips_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn skips_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f24_skips_cases(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_model::record_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn record_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f25_record_cases(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_model::expiry_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn expiry_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f26_expiry_cases(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_model::pace_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn pace_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f27_pace_cases(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_model::flate_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn flate_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f28_flate_cases(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_model::peer_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn peer_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f29_peer_cases(T31_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

impl Trace {
/// `moq_model::impl-Trace::bytes`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn bytes(&self) -> &[u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f30_bytes(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

/// `moq_model::Inflated`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Inflated(core::cell::UnsafeCell<mir::T4_Inflated>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Inflated {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f31_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Inflated {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Inflated {}

/// `moq_model::Step`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Step {
    More,
    Done,
    WrongSize,
    Malformed,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Step__into_mir(it: Step) -> mir::T10_Step {
    match it {
        Step::More => T10_Step::v0(),
        Step::Done => T10_Step::v1(),
        Step::WrongSize => T10_Step::v2(),
        Step::Malformed => T10_Step::v3(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Step__from_mir(it: mir::T10_Step) -> Step {
    match rt::Enum::variant_of(&it) {
        0 => Step::More,
        1 => Step::Done,
        2 => Step::WrongSize,
        3 => Step::Malformed,
        _ => rt::unreachable(),
    }
}

/// `moq_model::Segments`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Segments(core::cell::UnsafeCell<mir::T12_Segments>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Segments {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f32_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Segments {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Segments {}

/// `moq_model::PeerMap`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct PeerMap(core::cell::UnsafeCell<mir::T13_PeerMap>, core::marker::PhantomData<(*mut (),)>);

impl Drop for PeerMap {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f33_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for PeerMap {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for PeerMap {}

/// `moq_model::Trace`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Trace(core::cell::UnsafeCell<mir::T33_Trace>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Trace {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f34_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Trace {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Trace {}
