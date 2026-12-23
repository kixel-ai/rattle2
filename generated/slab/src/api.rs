// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

impl Cache {
/// `slab::cache::impl-Cache::advance`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn advance(&mut self, a0: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f0_advance(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::allocated`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn allocated(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f1_allocated(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::append`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn append(&mut self, a0: GroupId, a1: &[u8]) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f2_append(core::ptr::from_mut(self).cast::<u8>(), a0.0, T1_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() }) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::begin`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn begin(&mut self, a0: TrackId) -> Option<GroupId> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T3_Option = mir::f3_begin(core::ptr::from_mut(self).cast::<u8>(), a0.0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(GroupId(rt::field::<_, T0_GroupId>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Cache {
/// `slab::cache::impl-Cache::chunk`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn chunk(&self, a0: GroupId, a1: u32) -> Option<&[u8]> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T4_Option = mir::f4_chunk(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0.0, a1); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it = rt::field::<_, T1_RefSlice>(&it, 1, 0); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) }) } } }
}
}

impl Cache {
/// `slab::cache::impl-Cache::close`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn close(&mut self, a0: TrackId) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f5_close(core::ptr::from_mut(self).cast::<u8>(), a0.0) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::contains`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn contains(&self, a0: GroupId) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f6_contains(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0.0) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::expire`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn expire(&mut self, a0: u64, a1: u32) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f7_expire(core::ptr::from_mut(self).cast::<u8>(), a0, a1) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::finish`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn finish(&mut self, a0: GroupId) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f8_finish(core::ptr::from_mut(self).cast::<u8>(), a0.0) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::frame`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn frame(&self, a0: GroupId, a1: u32) -> Option<Frame> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T5_Option = mir::f9_frame(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0.0, a1); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Frame(rt::field::<_, T6_Frame>(&it, 1, 0), core::marker::PhantomData)) } } }
}
}

impl Cache {
/// `slab::cache::impl-Cache::kept`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn kept(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f10_kept(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u32, a1: u32, a2: u64) -> Cache {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Cache(core::cell::UnsafeCell::new(mir::f11_new(a0, a1, a2)), core::marker::PhantomData) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::open`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn open(&mut self) -> Option<TrackId> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T23_Option = mir::f12_open(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(TrackId(rt::field::<_, T2_TrackId>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Cache {
/// `slab::cache::impl-Cache::pin`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn pin(&mut self, a0: GroupId) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f13_pin(core::ptr::from_mut(self).cast::<u8>(), a0.0) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::push`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn push(&mut self, a0: GroupId, a1: &[u8]) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f14_push(core::ptr::from_mut(self).cast::<u8>(), a0.0, T1_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() }) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::resize`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn resize(&mut self, a0: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f15_resize(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::touch`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn touch(&mut self, a0: GroupId) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f16_touch(core::ptr::from_mut(self).cast::<u8>(), a0.0) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::trim`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn trim(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f17_trim(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::unpin`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn unpin(&mut self, a0: GroupId) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f18_unpin(core::ptr::from_mut(self).cast::<u8>(), a0.0) }
}
}

impl Cache {
/// `slab::cache::impl-Cache::used`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn used(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f19_used(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Frame {
/// `slab::cache::impl-Frame::end`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn end(&self) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f20_end(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Frame {
/// `slab::cache::impl-Frame::first`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn first(&self) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f21_first(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Frame {
/// `slab::cache::impl-Frame::is_finished`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_finished(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f22_is_finished(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl SliceRef {
/// `slab::store::impl-SliceRef::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn len(&self) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f23_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::allocated`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn allocated(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f24_allocated(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::append`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn append(&mut self, a0: &[u8]) -> Option<SliceRef> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T24_Option = mir::f25_append(core::ptr::from_mut(self).cast::<u8>(), T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(SliceRef(core::cell::UnsafeCell::new(rt::field::<_, T25_SliceRef>(&it, 1, 4)), core::marker::PhantomData)) } } }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::append_whole`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn append_whole(&mut self, a0: &[u8]) -> Option<SliceRef> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T24_Option = mir::f26_append_whole(core::ptr::from_mut(self).cast::<u8>(), T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(SliceRef(core::cell::UnsafeCell::new(rt::field::<_, T25_SliceRef>(&it, 1, 4)), core::marker::PhantomData)) } } }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::extend`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn extend(&mut self, a0: &mut SliceRef, a1: &[u8]) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f27_extend(core::ptr::from_mut(self).cast::<u8>(), core::ptr::from_mut(a0).cast::<u8>(), T1_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() }) }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::get`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn get(&self, a0: &SliceRef) -> Option<&[u8]> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T4_Option = mir::f28_get(core::ptr::from_ref(self).cast_mut().cast::<u8>(), core::ptr::from_ref(a0).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it = rt::field::<_, T1_RefSlice>(&it, 1, 0); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) }) } } }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u32, a1: u32) -> StreamSlab {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { StreamSlab(core::cell::UnsafeCell::new(mir::f29_new(a0, a1)), core::marker::PhantomData) }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::publish`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn publish(&mut self, a0: u32) -> Option<SliceRef> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T24_Option = mir::f30_publish(core::ptr::from_mut(self).cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(SliceRef(core::cell::UnsafeCell::new(rt::field::<_, T25_SliceRef>(&it, 1, 4)), core::marker::PhantomData)) } } }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::release`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn release(&mut self, a0: SliceRef) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f31_release(core::ptr::from_mut(self).cast::<u8>(), core::mem::ManuallyDrop::new(a0).0.get().read()) }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::slice`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn slice(&mut self, a0: &SliceRef, a1: u32, a2: u32) -> Option<SliceRef> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T24_Option = mir::f32_slice(core::ptr::from_mut(self).cast::<u8>(), core::ptr::from_ref(a0).cast_mut().cast::<u8>(), a1, a2); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(SliceRef(core::cell::UnsafeCell::new(rt::field::<_, T25_SliceRef>(&it, 1, 4)), core::marker::PhantomData)) } } }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::tail`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn tail(&mut self, a0: u32) -> Option<&mut [u8]> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T26_Option = mir::f33_tail(core::ptr::from_mut(self).cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it = rt::field::<_, T27_MutSlice>(&it, 1, 0); core::slice::from_raw_parts_mut(it.f0.cast::<u8>(), it.f1) }) } } }
}
}

impl StreamSlab {
/// `slab::store::impl-StreamSlab::trim`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn trim(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f34_trim(core::ptr::from_mut(self).cast::<u8>()) }
}
}

/// `slab::cases::cache_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn cache_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f35_cache_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `slab::cases::store_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn store_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f36_store_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `slab::cache::Cache`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Cache(core::cell::UnsafeCell<mir::T7_Cache>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Cache {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f37_drop(self.0.get().cast()) }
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

/// `slab::cache::TrackId`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct TrackId(mir::T2_TrackId, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for TrackId {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for TrackId {}

/// `slab::cache::Frame`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Frame(mir::T6_Frame, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Frame {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Frame {}

/// `slab::store::SliceRef`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct SliceRef(core::cell::UnsafeCell<mir::T25_SliceRef>, core::marker::PhantomData<(*mut (),)>);

impl Drop for SliceRef {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f38_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for SliceRef {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for SliceRef {}

/// `slab::store::StreamSlab`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct StreamSlab(core::cell::UnsafeCell<mir::T8_StreamSlab>, core::marker::PhantomData<(*mut (),)>);

impl Drop for StreamSlab {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f39_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for StreamSlab {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for StreamSlab {}
