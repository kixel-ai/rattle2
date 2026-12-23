// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

impl Notifier {
/// `wait::export::impl-Notifier::cancel`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn cancel(&self, a0: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f0_cancel(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Notifier {
/// `wait::export::impl-Notifier::close`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn close(&self, a0: &mut dyn FnMut(u64)) -> () {
    let mut a0 = a0;
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f1_close(core::ptr::from_ref(self).cast_mut().cast::<u8>(), T0_MutDyn { f0: (&raw mut a0).cast(), f1: rt::table_for::<&mut dyn FnMut(u64), 4294967295>() }) }
}
}

impl Notifier {
/// `wait::export::impl-Notifier::copy`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn copy(&self) -> Notifier {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Notifier(core::cell::UnsafeCell::new(mir::f2_copy(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Notifier {
/// `wait::export::impl-Notifier::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Notifier {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Notifier(core::cell::UnsafeCell::new(mir::f3_new()), core::marker::PhantomData) }
}
}

impl Notifier {
/// `wait::export::impl-Notifier::poll`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn poll(&self, a0: WaitKey) -> Option<State> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T17_Option = mir::f4_poll(core::ptr::from_ref(self).cast_mut().cast::<u8>(), WaitKey__into_mir(a0)); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(State(rt::field::<_, T8_State>(&it, 1, 0), core::marker::PhantomData)) } } }
}
}

impl Notifier {
/// `wait::export::impl-Notifier::publish`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn publish(&self, a0: &mut dyn FnMut(u64)) -> Option<u64> {
    let mut a0 = a0;
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T18_Option = mir::f5_publish(core::ptr::from_ref(self).cast_mut().cast::<u8>(), T0_MutDyn { f0: (&raw mut a0).cast(), f1: rt::table_for::<&mut dyn FnMut(u64), 4294967295>() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Notifier {
/// `wait::export::impl-Notifier::register`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn register(&self, a0: u64, a1: WaitKey) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f6_register(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0, WaitKey__into_mir(a1)) }
}
}

impl Notifier {
/// `wait::export::impl-Notifier::snapshot`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn snapshot(&self) -> Snapshot {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Snapshot(core::cell::UnsafeCell::new(mir::f7_snapshot(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Numbers {
/// `wait::export::impl-Numbers::cancel`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn cancel(&self, a0: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f8_cancel(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Numbers {
/// `wait::export::impl-Numbers::close`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn close(&self, a0: &mut dyn FnMut(u64)) -> () {
    let mut a0 = a0;
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f9_close(core::ptr::from_ref(self).cast_mut().cast::<u8>(), T0_MutDyn { f0: (&raw mut a0).cast(), f1: rt::table_for::<&mut dyn FnMut(u64), 4294967295>() }) }
}
}

impl Numbers {
/// `wait::export::impl-Numbers::copy`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn copy(&self) -> Numbers {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Numbers(core::cell::UnsafeCell::new(mir::f10_copy(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Numbers {
/// `wait::export::impl-Numbers::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: usize) -> Option<Numbers> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T29_Option = mir::f11_new(a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Numbers(core::cell::UnsafeCell::new(rt::field::<_, T22_Numbers>(&it, 1, 8)), core::marker::PhantomData)) } } }
}
}

impl Numbers {
/// `wait::export::impl-Numbers::poll_pop`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn poll_pop(&self, a0: &mut dyn FnMut(u64)) -> Option<Option<u64>> {
    let mut a0 = a0;
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T30_Option = mir::f12_poll_pop(core::ptr::from_ref(self).cast_mut().cast::<u8>(), T0_MutDyn { f0: (&raw mut a0).cast(), f1: rt::table_for::<&mut dyn FnMut(u64), 4294967295>() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it: T18_Option = rt::field::<_, T18_Option>(&it, 1, 0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } }) } } }
}
}

impl Numbers {
/// `wait::export::impl-Numbers::poll_push`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn poll_push(&self, a0: u64, a1: &mut dyn FnMut(u64)) -> Option<Result<(), ()>> {
    let mut a1 = a1;
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T31_Option = mir::f13_poll_push(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0, T0_MutDyn { f0: (&raw mut a1).cast(), f1: rt::table_for::<&mut dyn FnMut(u64), 4294967295>() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it: T32_Result = rt::field::<_, T32_Result>(&it, 1, 0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 1)), _ => Err(rt::field::<_, ()>(&it, 1, 1)) } }) } } }
}
}

impl Numbers {
/// `wait::export::impl-Numbers::register`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn register(&self, a0: u64, a1: WaitKey) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f14_register(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0, WaitKey__into_mir(a1)) }
}
}

impl Numbers {
/// `wait::export::impl-Numbers::snapshot`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn snapshot(&self) -> Snapshot {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Snapshot(core::cell::UnsafeCell::new(mir::f15_snapshot(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Scheduler {
/// `wait::export::impl-Scheduler::copy`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn copy(&self) -> Scheduler {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Scheduler(core::cell::UnsafeCell::new(mir::f16_copy(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Scheduler {
/// `wait::export::impl-Scheduler::finish`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn finish(&self, a0: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f17_finish(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Scheduler {
/// `wait::export::impl-Scheduler::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Scheduler {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Scheduler(core::cell::UnsafeCell::new(mir::f18_new()), core::marker::PhantomData) }
}
}

impl Scheduler {
/// `wait::export::impl-Scheduler::next`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn next(&self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T18_Option = mir::f19_next(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Scheduler {
/// `wait::export::impl-Scheduler::park`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn park(&self, a0: u64) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f20_park(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Scheduler {
/// `wait::export::impl-Scheduler::snapshot`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn snapshot(&self) -> Snapshot {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Snapshot(core::cell::UnsafeCell::new(mir::f21_snapshot(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Scheduler {
/// `wait::export::impl-Scheduler::spawn`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn spawn(&self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T18_Option = mir::f22_spawn(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Scheduler {
/// `wait::export::impl-Scheduler::wake`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn wake(&self, a0: u64) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f23_wake(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Snapshot {
/// `wait::export::impl-Snapshot::words`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn words(&self) -> &[u64] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f24_words(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u64>(), it.f1) } }
}
}

impl State {
/// `wait::state::impl-State::is_closed`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_closed(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f25_is_closed(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl State {
/// `wait::state::impl-State::version`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn version(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f26_version(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl WaitKey {
/// `wait::state::impl-WaitKey::at_least`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn at_least(a0: u64) -> WaitKey {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { WaitKey__from_mir(mir::f27_at_least(a0)) }
}
}

impl WaitKey {
/// `wait::state::impl-WaitKey::closed`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn closed() -> WaitKey {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { WaitKey__from_mir(mir::f28_closed()) }
}
}

impl WaitKey {
/// `wait::state::impl-WaitKey::room_for`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn room_for(a0: u64) -> WaitKey {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { WaitKey__from_mir(mir::f29_room_for(a0)) }
}
}

impl WaitKey {
/// `wait::state::impl-WaitKey::version_gt`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn version_gt(a0: u64) -> WaitKey {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { WaitKey__from_mir(mir::f30_version_gt(a0)) }
}
}

/// `wait::cases::wait_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn wait_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f31_wait_cases(T41_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `wait::export::Notifier`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Notifier(core::cell::UnsafeCell<mir::T1_Notifier>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Notifier {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f32_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Notifier {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Notifier {}

/// `wait::state::WaitKey`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum WaitKey {
    Closed,
    VersionGt(u64),
    AtLeast(u64),
    RoomFor(u64),
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn WaitKey__into_mir(it: WaitKey) -> mir::T16_WaitKey {
    match it {
        WaitKey::Closed => T16_WaitKey::v0(),
        WaitKey::VersionGt(f0) => T16_WaitKey::v1(f0),
        WaitKey::AtLeast(f0) => T16_WaitKey::v2(f0),
        WaitKey::RoomFor(f0) => T16_WaitKey::v3(f0),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn WaitKey__from_mir(it: mir::T16_WaitKey) -> WaitKey {
    match rt::Enum::variant_of(&it) {
        0 => WaitKey::Closed,
        1 => WaitKey::VersionGt(rt::field::<_, u64>(&it, 1, 8)),
        2 => WaitKey::AtLeast(rt::field::<_, u64>(&it, 2, 8)),
        3 => WaitKey::RoomFor(rt::field::<_, u64>(&it, 3, 8)),
        _ => rt::unreachable(),
    }
}

/// `wait::state::State`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct State(mir::T8_State, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for State {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for State {}

/// `wait::export::Snapshot`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Snapshot(core::cell::UnsafeCell<mir::T19_Snapshot>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Snapshot {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f33_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Snapshot {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Snapshot {}

/// `wait::export::Numbers`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Numbers(core::cell::UnsafeCell<mir::T22_Numbers>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Numbers {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f34_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Numbers {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Numbers {}

/// `wait::export::Scheduler`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Scheduler(core::cell::UnsafeCell<mir::T33_Scheduler>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Scheduler {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f35_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Scheduler {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Scheduler {}
