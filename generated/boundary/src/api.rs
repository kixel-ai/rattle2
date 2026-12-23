// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

/// `boundary::mask`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn mask(a0: Column) -> u8 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f0_mask(a0.0) }
}

/// `boundary::remaining`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn remaining(a0: u64, a1: u64, a2: u64) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f1_remaining(a0, a1, a2) }
}

/// `boundary::count_if`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn count_if(a0: &[u8], a1: &mut dyn FnMut(u8) -> bool) -> usize {
    let mut a1 = a1;
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f2_count_if(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, T2_MutDyn { f0: (&raw mut a1).cast(), f1: rt::table_for::<&mut dyn FnMut(u8) -> bool, 4294967295>() }) }
}

/// `boundary::deposit`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn deposit(a0: u64) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f3_deposit(a0) }
}

/// `boundary::first_digit`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn first_digit(a0: &str) -> Option<u32> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T4_Option = mir::f4_first_digit(T3_RefStr { f0: T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut() } }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u32>(&it, 1, 4)) } } }
}

/// `boundary::reverse`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn reverse(a0: &mut [u8]) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f5_reverse(T5_MutSlice { f1: a0.len(), f0: a0.as_mut_ptr().cast() }) }
}

/// `boundary::operators`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn operators(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f6_operators(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::zoo`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn zoo(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f7_zoo(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::levels`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn levels(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f8_levels(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::count_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn count_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f9_count_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::deposit_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn deposit_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f10_deposit_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::digit_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn digit_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f11_digit_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::mask_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn mask_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f12_mask_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::remaining_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn remaining_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f13_remaining_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::reverse_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn reverse_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f14_reverse_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::owned::hash`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn hash(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f15_hash(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::owned::joined`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn joined(a0: Option<Journal>, a1: Option<&Journal>) -> Journal {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Journal(core::cell::UnsafeCell::new(mir::f16_joined(match a0 { None => T6_Option::v0(), Some(it) => T6_Option::v1(core::mem::ManuallyDrop::new(it).0.get().read()) }, match a1 { None => T11_Option::v0(), Some(it) => T11_Option::v1(core::ptr::from_ref(it).cast_mut().cast::<u8>()) })), core::marker::PhantomData) }
}

/// `boundary::owned::longer`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn longer<'a>(a0: &'a Journal, a1: &'a Journal) -> &'a Journal {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { &*mir::f17_longer(core::ptr::from_ref(a0).cast_mut().cast::<u8>(), core::ptr::from_ref(a1).cast_mut().cast::<u8>()).cast::<Journal>() }
}

/// `boundary::owned::owned_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn owned_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f18_owned_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::owned::returned`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn returned() -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f19_returned() }
}

impl Address {
/// `boundary::owned::impl-Address::is_none`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_none(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f20_is_none(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Address {
/// `boundary::owned::impl-Address::none`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn none() -> Address {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Address(mir::f21_none(), core::marker::PhantomData) }
}
}

impl Counter {
/// `boundary::owned::impl-Counter::add`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn add(&self, a0: u32) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f22_add(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Counter {
/// `boundary::owned::impl-Counter::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Counter {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Counter(core::cell::UnsafeCell::new(mir::f23_new()), core::marker::PhantomData) }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::append`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn append(&mut self, a0: Journal) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f24_append(core::ptr::from_mut(self).cast::<u8>(), core::mem::ManuallyDrop::new(a0).0.get().read()) }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::bytes`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn bytes(&self) -> &[u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f25_bytes(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::bytes_mut`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn bytes_mut(&mut self) -> &mut [u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f26_bytes_mut(core::ptr::from_mut(self).cast::<u8>()); core::slice::from_raw_parts_mut(it.f0.cast::<u8>(), it.f1) } }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::finish`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn finish(self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f27_finish(core::mem::ManuallyDrop::new(self).0.get().read()) }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Self {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Journal(core::cell::UnsafeCell::new(mir::f28_new()), core::marker::PhantomData) }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::push`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn push(&mut self, a0: u8) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f29_push(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::reader`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn reader(&self) -> Reader<'_> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Reader(core::cell::UnsafeCell::new(mir::f30_reader(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::take`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn take(&mut self) -> Option<Self> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T6_Option = mir::f31_take(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Journal(core::cell::UnsafeCell::new(rt::field::<_, T7_Journal>(&it, 1, 0)), core::marker::PhantomData)) } } }
}
}

impl Loan {
/// `boundary::owned::impl-Loan::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: &[u8]) -> Loan {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Loan(core::cell::UnsafeCell::new(mir::f32_new(a0, T1_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}
}

impl Loan {
/// `boundary::owned::impl-Loan::notes`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn notes(&self) -> &[u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f33_notes(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

impl<'a> Reader<'a> {
/// `boundary::owned::impl-Reader-a::next`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn next(&mut self) -> Option<u8> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T18_Option = mir::f34_next(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u8>(&it, 1, 1)) } } }
}
}

impl<'a> Reader<'a> {
/// `boundary::owned::impl-Reader-a::rest`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn rest(&self) -> &'a [u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f35_rest(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

impl Shared {
/// `boundary::owned::impl-Shared::add`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn add(&self, a0: u32) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f36_add(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Shared {
/// `boundary::owned::impl-Shared::again`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn again(&self) -> Shared {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Shared(core::cell::UnsafeCell::new(mir::f37_again(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Shared {
/// `boundary::owned::impl-Shared::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Shared {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Shared(core::cell::UnsafeCell::new(mir::f38_new()), core::marker::PhantomData) }
}
}

impl Vault {
/// `boundary::owned::impl-Vault::deposit`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn deposit(&self, a0: u64) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f39_deposit(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Vault {
/// `boundary::owned::impl-Vault::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Vault {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Vault(core::cell::UnsafeCell::new(mir::f40_new()), core::marker::PhantomData) }
}
}

/// `boundary::Column`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Column(mir::T0_Column, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Column {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Column {}

impl TryFrom<u32> for Column {
    type Error = ();

    #[inline]
    fn try_from(value: u32) -> Result<Column, ()> {
        // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
        unsafe { { let it: T29_Result = mir::f41_try_from(value); match rt::Enum::variant_of(&it) { 0 => Ok(Column(rt::field::<_, T0_Column>(&it, 0, 4), core::marker::PhantomData)), _ => Err(rt::field::<_, ()>(&it, 1, 4)) } } }
    }
}

impl From<Column> for u32 {
    #[inline]
    fn from(value: Column) -> u32 {
        // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
        unsafe { mir::f42_from(value.0) }
    }
}

/// `boundary::owned::Journal`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Journal(core::cell::UnsafeCell<mir::T7_Journal>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Journal {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f43_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Journal {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Journal {}

/// `boundary::owned::Address`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Address(mir::T12_Address, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Address {}

/// `boundary::owned::Counter`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Counter(core::cell::UnsafeCell<mir::T13_Counter>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Counter {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f44_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Counter {}

/// `boundary::owned::Reader`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Reader<'a>(core::cell::UnsafeCell<mir::T16_Reader>, core::marker::PhantomData<(*mut (), fn(&'a ()) -> &'a (),)>);

impl<'a> Drop for Reader<'a> {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f45_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Send for Reader<'a> {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Sync for Reader<'a> {}

/// `boundary::owned::Loan`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Loan(core::cell::UnsafeCell<mir::T17_Loan>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Loan {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f46_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Loan {}

/// `boundary::owned::Shared`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Shared(core::cell::UnsafeCell<mir::T19_Shared>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Shared {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f47_drop(self.0.get().cast()) }
    }
}

/// `boundary::owned::Vault`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Vault(core::cell::UnsafeCell<mir::T21_Vault>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Vault {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f48_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Vault {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Vault {}
