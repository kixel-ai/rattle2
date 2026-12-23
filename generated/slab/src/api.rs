// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

impl Cache {
/// `slab::cache::impl-Cache::advance`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn advance(&mut self, a0: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f0_advance(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::allocated`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn allocated(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f1_allocated(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::append`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn append(&mut self, a0: GroupId, a1: &[u8]) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f2_append(core::ptr::from_mut(self).cast::<u8>(), a0.0, T1_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() }) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::begin`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn begin(&mut self, a0: u32) -> Option<GroupId> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T2_Option = mir::f3_begin(core::ptr::from_mut(self).cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(GroupId(rt::field::<_, T0_GroupId>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Cache {
/// `slab::cache::impl-Cache::chunk`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn chunk(&self, a0: GroupId, a1: u32) -> Option<&[u8]> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T3_Option = mir::f4_chunk(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0.0, a1); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it = rt::field::<_, T1_RefSlice>(&it, 1, 0); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) }) } } }
}
}

impl Cache {
/// `slab::cache::impl-Cache::close`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn close(&mut self, a0: u32) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f5_close(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::expire`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn expire(&mut self, a0: u64, a1: u32) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f6_expire(core::ptr::from_mut(self).cast::<u8>(), a0, a1) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::finish`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn finish(&mut self, a0: GroupId) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f7_finish(core::ptr::from_mut(self).cast::<u8>(), a0.0) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::frame`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn frame(&self, a0: GroupId, a1: u32) -> Option<Frame> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T4_Option = mir::f8_frame(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0.0, a1); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Frame(rt::field::<_, T5_Frame>(&it, 1, 4), core::marker::PhantomData)) } } }
}
}

impl Cache {
/// `slab::cache::impl-Cache::kept`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn kept(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f9_kept(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn new(a0: u32, a1: u32, a2: u64) -> Cache {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Cache(core::cell::UnsafeCell::new(mir::f10_new(a0, a1, a2)), core::marker::PhantomData) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::open`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn open(&mut self) -> Option<u32> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T13_Option = mir::f11_open(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u32>(&it, 1, 4)) } } }
}
}

impl Cache {
/// `slab::cache::impl-Cache::pin`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn pin(&mut self, a0: GroupId) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f12_pin(core::ptr::from_mut(self).cast::<u8>(), a0.0) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::push`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn push(&mut self, a0: GroupId, a1: &[u8]) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f13_push(core::ptr::from_mut(self).cast::<u8>(), a0.0, T1_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() }) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::resize`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn resize(&mut self, a0: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f14_resize(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::touch`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn touch(&mut self, a0: GroupId) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f15_touch(core::ptr::from_mut(self).cast::<u8>(), a0.0) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::unpin`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn unpin(&mut self, a0: GroupId) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f16_unpin(core::ptr::from_mut(self).cast::<u8>(), a0.0) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::used`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn used(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f17_used(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Frame {
/// `slab::cache::impl-Frame::end`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn end(&self) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f18_end(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Frame {
/// `slab::cache::impl-Frame::first`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn first(&self) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f19_first(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl SliceRef {
/// `slab::store::impl-SliceRef::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn len(&self) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f20_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::allocated`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn allocated(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f21_allocated(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::append`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn append(&mut self, a0: &[u8]) -> Option<SliceRef> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T20_Option = mir::f22_append(core::ptr::from_mut(self).cast::<u8>(), T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(SliceRef(core::cell::UnsafeCell::new(rt::field::<_, T21_SliceRef>(&it, 1, 4)), core::marker::PhantomData)) } } }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::append_whole`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn append_whole(&mut self, a0: &[u8]) -> Option<SliceRef> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T20_Option = mir::f23_append_whole(core::ptr::from_mut(self).cast::<u8>(), T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(SliceRef(core::cell::UnsafeCell::new(rt::field::<_, T21_SliceRef>(&it, 1, 4)), core::marker::PhantomData)) } } }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::extend`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn extend(&mut self, a0: &mut SliceRef, a1: &[u8]) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f24_extend(core::ptr::from_mut(self).cast::<u8>(), core::ptr::from_mut(a0).cast::<u8>(), T1_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() }) }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::get`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn get(&self, a0: &SliceRef) -> Option<&[u8]> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T3_Option = mir::f25_get(core::ptr::from_ref(self).cast_mut().cast::<u8>(), core::ptr::from_ref(a0).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it = rt::field::<_, T1_RefSlice>(&it, 1, 0); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) }) } } }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn new(a0: u32, a1: u32) -> StreamSlab {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { StreamSlab(core::cell::UnsafeCell::new(mir::f26_new(a0, a1)), core::marker::PhantomData) }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::publish`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn publish(&mut self, a0: u32) -> Option<SliceRef> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T20_Option = mir::f27_publish(core::ptr::from_mut(self).cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(SliceRef(core::cell::UnsafeCell::new(rt::field::<_, T21_SliceRef>(&it, 1, 4)), core::marker::PhantomData)) } } }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::release`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn release(&mut self, a0: SliceRef) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f28_release(core::ptr::from_mut(self).cast::<u8>(), core::mem::ManuallyDrop::new(a0).0.get().read()) }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::slice`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn slice(&mut self, a0: &SliceRef, a1: u32, a2: u32) -> Option<SliceRef> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T20_Option = mir::f29_slice(core::ptr::from_mut(self).cast::<u8>(), core::ptr::from_ref(a0).cast_mut().cast::<u8>(), a1, a2); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(SliceRef(core::cell::UnsafeCell::new(rt::field::<_, T21_SliceRef>(&it, 1, 4)), core::marker::PhantomData)) } } }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::tail`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn tail(&mut self, a0: u32) -> Option<&mut [u8]> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T22_Option = mir::f30_tail(core::ptr::from_mut(self).cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it = rt::field::<_, T23_MutSlice>(&it, 1, 0); core::slice::from_raw_parts_mut(it.f0.cast::<u8>(), it.f1) }) } } }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::trim`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn trim(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f31_trim(core::ptr::from_mut(self).cast::<u8>()) }
}
}

/// `slab::cases::cache_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn cache_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f32_cache_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `slab::cases::store_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
pub fn store_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f33_store_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `slab::cache::Cache`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Cache(core::cell::UnsafeCell<mir::T6_Cache>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Cache {
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f34_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Cache {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Cache {}

/// `slab::arena::GroupId`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct GroupId(mir::T0_GroupId, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for GroupId {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for GroupId {}

/// `slab::cache::Frame`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Frame(mir::T5_Frame, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Frame {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Frame {}

/// `slab::store::SliceRef`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct SliceRef(core::cell::UnsafeCell<mir::T21_SliceRef>, core::marker::PhantomData<(*mut (),)>);

impl Drop for SliceRef {
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f35_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for SliceRef {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for SliceRef {}

/// `slab::store::StreamSlab`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct StreamSlab(core::cell::UnsafeCell<mir::T7_StreamSlab>, core::marker::PhantomData<(*mut (),)>);

impl Drop for StreamSlab {
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f36_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for StreamSlab {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for StreamSlab {}
