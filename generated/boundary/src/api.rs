// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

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

/// `boundary::crossing::after`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn after(a0: &[Acked], a1: usize) -> &[Acked] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f15_after(T6_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1); core::slice::from_raw_parts(it.f0.cast::<Acked>(), it.f1) } }
}

/// `boundary::crossing::after_mut`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn after_mut(a0: &mut [Acked], a1: usize) -> &mut [Acked] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f16_after_mut(T7_MutSlice { f1: a0.len(), f0: a0.as_mut_ptr().cast() }, a1); core::slice::from_raw_parts_mut(it.f0.cast::<Acked>(), it.f1) } }
}

/// `boundary::crossing::crossing_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn crossing_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f17_crossing_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::crossing::cut`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn cut(a0: &mut Vec<u8>, a1: usize) -> Option<Vec<u8>> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { let mut lent_a0 = { let (block, capacity, len) = rt::vec_parts(core::mem::take(a0)); T8_Vec { f0: T9_Header { f0: block, f1: capacity, f2: len }, f1: T10_Global {} } }; let result = mir::f18_cut((&raw mut lent_a0).cast::<u8>(), a1); *a0 = { let it = lent_a0.f0; rt::vec_from(it.f0, it.f1, it.f2) }; { let it: T11_Option = result; match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it = rt::field::<_, T8_Vec>(&it, 1, 0).f0; rt::vec_from(it.f0, it.f1, it.f2) }) } } }
}

/// `boundary::crossing::decode`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn decode(a0: &[u8]) -> Result<Signal, Refused> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T12_Result = mir::f19_decode(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => Ok(Signal__from_mir(rt::field::<_, T13_Signal>(&it, 0, 0))), _ => Err(Refused__from_mir(rt::field::<_, T15_Refused>(&it, 1, 4))) } } }
}

/// `boundary::crossing::encode`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn encode(a0: Signal, a1: &mut Vec<u8>) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { let mut lent_a1 = { let (block, capacity, len) = rt::vec_parts(core::mem::take(a1)); T8_Vec { f0: T9_Header { f0: block, f1: capacity, f2: len }, f1: T10_Global {} } }; let result = mir::f20_encode(Signal__into_mir(a0), (&raw mut lent_a1).cast::<u8>()); *a1 = { let it = lent_a1.f0; rt::vec_from(it.f0, it.f1, it.f2) }; result }
}

/// `boundary::crossing::extended`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn extended(a0: Vec<u8>, a1: &[u8]) -> Vec<u8> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f21_extended({ let (block, capacity, len) = rt::vec_parts(a0); T8_Vec { f0: T9_Header { f0: block, f1: capacity, f2: len }, f1: T10_Global {} } }, T1_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() }).f0; rt::vec_from(it.f0, it.f1, it.f2) } }
}

/// `boundary::crossing::halve`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn halve(a0: &mut [Acked]) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f22_halve(T7_MutSlice { f1: a0.len(), f0: a0.as_mut_ptr().cast() }) }
}

/// `boundary::crossing::part`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn part<'a>(a0: &'a [u8], a1: &'a [Acked]) -> Part<'a> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Part__from_mir(mir::f23_part(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, T6_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() })) }
}

/// `boundary::crossing::swapped`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn swapped(a0: Only) -> Only {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Only__from_mir(mir::f24_swapped(Only__into_mir(a0))) }
}

/// `boundary::crossing::turned`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn turned(a0: Event) -> Event {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Event__from_mir(mir::f25_turned(Event__into_mir(a0))) }
}

/// `boundary::crossing::unused`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn unused(a0: &[Acked]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f26_unused(T6_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::crossing::weight`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn weight(a0: Event) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f27_weight(Event__into_mir(a0)) }
}

impl Acked {
/// `boundary::crossing::impl-Acked::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: u16) -> Option<Acked> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T20_Option = mir::f28_new(a0, a1); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Acked(rt::field::<_, T21_Acked>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Acked {
/// `boundary::crossing::impl-Acked::packet`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn packet(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f29_packet(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Acked {
/// `boundary::crossing::impl-Acked::size`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn size(&self) -> u16 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f30_size(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Signal {
/// `boundary::crossing::impl-Signal::size`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn size(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { let mut lent_self = Signal__into_mir((*self)); let result = mir::f31_size((&raw mut lent_self).cast::<u8>()); result }
}
}

/// `boundary::owned::hash`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn hash(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f32_hash(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::owned::joined`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn joined(a0: Option<Journal>, a1: Option<&Journal>) -> Journal {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Journal(core::cell::UnsafeCell::new(mir::f33_joined(match a0 { None => T22_Option::v0(), Some(it) => T22_Option::v1(core::mem::ManuallyDrop::new(it).0.get().read()) }, match a1 { None => T23_Option::v0(), Some(it) => T23_Option::v1(core::ptr::from_ref(it).cast_mut().cast::<u8>()) })), core::marker::PhantomData) }
}

/// `boundary::owned::longer`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn longer<'a>(a0: &'a Journal, a1: &'a Journal) -> &'a Journal {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { &*mir::f34_longer(core::ptr::from_ref(a0).cast_mut().cast::<u8>(), core::ptr::from_ref(a1).cast_mut().cast::<u8>()).cast::<Journal>() }
}

/// `boundary::owned::owned_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn owned_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f35_owned_cases(T1_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boundary::owned::returned`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn returned() -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f36_returned() }
}

impl Address {
/// `boundary::owned::impl-Address::is_none`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_none(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f37_is_none(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Address {
/// `boundary::owned::impl-Address::none`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn none() -> Address {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Address(mir::f38_none(), core::marker::PhantomData) }
}
}

impl Counter {
/// `boundary::owned::impl-Counter::add`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn add(&self, a0: u32) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f39_add(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Counter {
/// `boundary::owned::impl-Counter::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Counter {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Counter(core::cell::UnsafeCell::new(mir::f40_new()), core::marker::PhantomData) }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::append`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn append(&mut self, a0: Journal) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f41_append(core::ptr::from_mut(self).cast::<u8>(), core::mem::ManuallyDrop::new(a0).0.get().read()) }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::bytes`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn bytes(&self) -> &[u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f42_bytes(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::bytes_mut`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn bytes_mut(&mut self) -> &mut [u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f43_bytes_mut(core::ptr::from_mut(self).cast::<u8>()); core::slice::from_raw_parts_mut(it.f0.cast::<u8>(), it.f1) } }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::finish`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn finish(self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f44_finish(core::mem::ManuallyDrop::new(self).0.get().read()) }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Self {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Journal(core::cell::UnsafeCell::new(mir::f45_new()), core::marker::PhantomData) }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::push`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn push(&mut self, a0: u8) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f46_push(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::reader`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn reader(&self) -> Reader<'_> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Reader(core::cell::UnsafeCell::new(mir::f47_reader(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Journal {
/// `boundary::owned::impl-Journal::take`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn take(&mut self) -> Option<Self> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T22_Option = mir::f48_take(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Journal(core::cell::UnsafeCell::new(rt::field::<_, T19_Journal>(&it, 1, 0)), core::marker::PhantomData)) } } }
}
}

impl Loan {
/// `boundary::owned::impl-Loan::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: &[u8]) -> Loan {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Loan(core::cell::UnsafeCell::new(mir::f49_new(a0, T1_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}
}

impl Loan {
/// `boundary::owned::impl-Loan::notes`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn notes(&self) -> &[u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f50_notes(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

impl<'a> Reader<'a> {
/// `boundary::owned::impl-Reader-a::next`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn next(&mut self) -> Option<u8> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T30_Option = mir::f51_next(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u8>(&it, 1, 1)) } } }
}
}

impl<'a> Reader<'a> {
/// `boundary::owned::impl-Reader-a::rest`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn rest(&self) -> &'a [u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f52_rest(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

impl Shared {
/// `boundary::owned::impl-Shared::add`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn add(&self, a0: u32) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f53_add(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Shared {
/// `boundary::owned::impl-Shared::again`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn again(&self) -> Shared {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Shared(core::cell::UnsafeCell::new(mir::f54_again(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Shared {
/// `boundary::owned::impl-Shared::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Shared {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Shared(core::cell::UnsafeCell::new(mir::f55_new()), core::marker::PhantomData) }
}
}

impl Vault {
/// `boundary::owned::impl-Vault::deposit`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn deposit(&self, a0: u64) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f56_deposit(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Vault {
/// `boundary::owned::impl-Vault::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Vault {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Vault(core::cell::UnsafeCell::new(mir::f57_new()), core::marker::PhantomData) }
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
        unsafe { { let it: T41_Result = mir::f58_try_from(value); match rt::Enum::variant_of(&it) { 0 => Ok(Column(rt::field::<_, T0_Column>(&it, 0, 4), core::marker::PhantomData)), _ => Err(rt::field::<_, ()>(&it, 1, 4)) } } }
    }
}

impl From<Column> for u32 {
    #[inline]
    fn from(value: Column) -> u32 {
        // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
        unsafe { mir::f59_from(value.0) }
    }
}

/// `boundary::crossing::Acked`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Acked(mir::T21_Acked, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Acked {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Acked {}

/// `boundary::crossing::Signal`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Signal {
    Idle,
    Level(u32),
    Span { start: u64, len: u16 },
    At(Column),
    Near(Option<Column>, bool),
    Wide(u128),
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Signal__into_mir(it: Signal) -> mir::T13_Signal {
    match it {
        Signal::Idle => T13_Signal::v0(),
        Signal::Level(f0) => T13_Signal::v1(f0),
        Signal::Span { start: f0, len: f1 } => T13_Signal::v2(f0, f1),
        Signal::At(f0) => T13_Signal::v3(f0.0),
        Signal::Near(f0, f1) => T13_Signal::v4(match f0 { None => T14_Option::v0(), Some(it) => T14_Option::v1(it.0) }, f1),
        Signal::Wide(f0) => T13_Signal::v5(f0),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Signal__from_mir(it: mir::T13_Signal) -> Signal {
    match rt::Enum::variant_of(&it) {
        0 => Signal::Idle,
        1 => Signal::Level(rt::field::<_, u32>(&it, 1, 4)),
        2 => Signal::Span { start: rt::field::<_, u64>(&it, 2, 8), len: rt::field::<_, u16>(&it, 2, 16) },
        3 => Signal::At(Column(rt::field::<_, T0_Column>(&it, 3, 4), core::marker::PhantomData)),
        4 => Signal::Near({ let it: T14_Option = rt::field::<_, T14_Option>(&it, 4, 4); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Column(rt::field::<_, T0_Column>(&it, 1, 4), core::marker::PhantomData)) } }, rt::field::<_, bool>(&it, 4, 12)),
        5 => Signal::Wide(rt::field::<_, u128>(&it, 5, 16)),
        _ => rt::unreachable(),
    }
}

/// `boundary::crossing::Refused`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Refused {
    Short = 3,
    Unknown = 7,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Refused__into_mir(it: Refused) -> mir::T15_Refused {
    match it {
        Refused::Short => T15_Refused::v0(),
        Refused::Unknown => T15_Refused::v1(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Refused__from_mir(it: mir::T15_Refused) -> Refused {
    match rt::Enum::variant_of(&it) {
        0 => Refused::Short,
        1 => Refused::Unknown,
        _ => rt::unreachable(),
    }
}

/// `boundary::crossing::Part`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Part<'a> {
    Bytes(&'a [u8]),
    Text(&'a str),
    Acks { acks: &'a [Acked] },
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Part__into_mir<'a>(it: Part<'a>) -> mir::T16_Part {
    match it {
        Part::Bytes(f0) => T16_Part::v0(T1_RefSlice { f1: f0.len(), f0: f0.as_ptr().cast_mut().cast() }),
        Part::Text(f0) => T16_Part::v1(T3_RefStr { f0: T1_RefSlice { f1: f0.len(), f0: f0.as_ptr().cast_mut() } }),
        Part::Acks { acks: f0 } => T16_Part::v2(T6_RefSlice { f1: f0.len(), f0: f0.as_ptr().cast_mut().cast() }),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Part__from_mir<'a>(it: mir::T16_Part) -> Part<'a> {
    match rt::Enum::variant_of(&it) {
        0 => Part::Bytes({ let it = rt::field::<_, T1_RefSlice>(&it, 0, rt::pick(4, 8)); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) }),
        1 => Part::Text({ let it = rt::field::<_, T3_RefStr>(&it, 1, rt::pick(4, 8)).f0; core::str::from_utf8_unchecked(core::slice::from_raw_parts(it.f0, it.f1)) }),
        2 => Part::Acks { acks: { let it = rt::field::<_, T6_RefSlice>(&it, 2, rt::pick(4, 8)); core::slice::from_raw_parts(it.f0.cast::<Acked>(), it.f1) } },
        _ => rt::unreachable(),
    }
}

/// `boundary::crossing::Only`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Only {
    Pair(u8, u32),
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Only__into_mir(it: Only) -> mir::T17_Only {
    match it {
        Only::Pair(f0, f1) => T17_Only { f0: f0, f1: f1 },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Only__from_mir(it: mir::T17_Only) -> Only {
    match 0 {
        0 => Only::Pair(it.f0, it.f1),
        _ => rt::unreachable(),
    }
}

/// `boundary::crossing::Event`. It has no invariant, so any value will do.
pub enum Event {
    Closed,
    Data(Vec<u8>),
    Noted { journal: Journal, signal: Signal },
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Event__into_mir(it: Event) -> mir::T18_Event {
    match it {
        Event::Closed => T18_Event::v0(),
        Event::Data(f0) => T18_Event::v1({ let (block, capacity, len) = rt::vec_parts(f0); T8_Vec { f0: T9_Header { f0: block, f1: capacity, f2: len }, f1: T10_Global {} } }),
        Event::Noted { journal: f0, signal: f1 } => T18_Event::v2(core::mem::ManuallyDrop::new(f0).0.get().read(), Signal__into_mir(f1)),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Event__from_mir(it: mir::T18_Event) -> Event {
    match rt::Enum::variant_of(&it) {
        0 => Event::Closed,
        1 => Event::Data({ let it = rt::field::<_, T8_Vec>(&it, 1, rt::pick(4, 8)).f0; rt::vec_from(it.f0, it.f1, it.f2) }),
        2 => Event::Noted { journal: Journal(core::cell::UnsafeCell::new(rt::field::<_, T19_Journal>(&it, 2, rt::pick(4, 8))), core::marker::PhantomData), signal: Signal__from_mir(rt::field::<_, T13_Signal>(&it, 2, rt::pick(16, 32))) },
        _ => rt::unreachable(),
    }
}

/// `boundary::owned::Journal`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Journal(core::cell::UnsafeCell<mir::T19_Journal>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Journal {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f60_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Journal {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Journal {}

/// `boundary::owned::Address`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Address(mir::T24_Address, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Address {}

/// `boundary::owned::Counter`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Counter(core::cell::UnsafeCell<mir::T25_Counter>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Counter {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f61_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Counter {}

/// `boundary::owned::Reader`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Reader<'a>(core::cell::UnsafeCell<mir::T28_Reader>, core::marker::PhantomData<(*mut (), fn(&'a ()) -> &'a (),)>);

impl<'a> Drop for Reader<'a> {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f62_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Send for Reader<'a> {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Sync for Reader<'a> {}

/// `boundary::owned::Loan`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Loan(core::cell::UnsafeCell<mir::T29_Loan>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Loan {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f63_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Loan {}

/// `boundary::owned::Shared`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Shared(core::cell::UnsafeCell<mir::T31_Shared>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Shared {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f64_drop(self.0.get().cast()) }
    }
}

/// `boundary::owned::Vault`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Vault(core::cell::UnsafeCell<mir::T33_Vault>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Vault {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f65_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Vault {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Vault {}
