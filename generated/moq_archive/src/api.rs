// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

/// `moq_archive::key::encode_segment`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn encode_segment(a0: &[u8], a1: bool) -> Vec<u8> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f0_encode_segment(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1).f0; rt::vec_from(it.f0, it.f1, it.f2) } }
}

/// `moq_archive::key::decode_segment`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn decode_segment(a0: &[u8], a1: bool) -> Option<Vec<u8>> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T4_Option = mir::f1_decode_segment(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it = rt::field::<_, T1_Vec>(&it, 1, 0).f0; rt::vec_from(it.f0, it.f1, it.f2) }) } } }
}

/// `moq_archive::key::parse`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn parse(a0: &[u8]) -> Result<Key, Refused> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T5_Result = mir::f2_parse(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => Ok(Key__from_mir(rt::field::<_, T6_Key>(&it, 0, 0))), _ => Err(Refused__from_mir(rt::field::<_, T9_Refused>(&it, 1, rt::pick(4, 8)))) } } }
}

impl Start {
/// `moq_archive::key::impl-Start::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: u64) -> Result<Start, Refused> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T10_Result = mir::f3_new(a0, a1); match rt::Enum::variant_of(&it) { 0 => Ok(Start(rt::field::<_, T8_Start>(&it, 0, 8), core::marker::PhantomData)), _ => Err(Refused__from_mir(rt::field::<_, T9_Refused>(&it, 1, 1))) } } }
}
}

impl Start {
/// `moq_archive::key::impl-Start::group`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn group(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f4_group(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Start {
/// `moq_archive::key::impl-Start::frame`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn frame(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f5_frame(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

/// `moq_archive::table::decode`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn decode(a0: &[u8], a1: bool) -> Result<Table, Broken> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T11_Result = mir::f6_decode(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1); match rt::Enum::variant_of(&it) { 0 => Ok(Table(core::cell::UnsafeCell::new(rt::field::<_, T12_Table>(&it, 0, 0)), core::marker::PhantomData)), _ => Err(Broken__from_mir(rt::field::<_, T20_Broken>(&it, 1, 0))) } } }
}

impl Frame {
/// `moq_archive::table::impl-Frame::timestamp`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn timestamp(&self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T21_Option = mir::f7_timestamp(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Frame {
/// `moq_archive::table::impl-Frame::start`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn start(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f8_start(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Frame {
/// `moq_archive::table::impl-Frame::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn len(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f9_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Entry {
/// `moq_archive::table::impl-Entry::sequence`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn sequence(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f10_sequence(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Entry {
/// `moq_archive::table::impl-Entry::end`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn end(&self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T21_Option = mir::f11_end(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Entry {
/// `moq_archive::table::impl-Entry::frames`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn frames(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f12_frames(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Run {
/// `moq_archive::table::impl-Run::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: u64) -> Run {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Run(mir::f13_new(a0, a1), core::marker::PhantomData) }
}
}

impl Run {
/// `moq_archive::table::impl-Run::start`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn start(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f14_start(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Run {
/// `moq_archive::table::impl-Run::end`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn end(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f15_end(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Table {
/// `moq_archive::table::impl-Table::frame_start`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn frame_start(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f16_frame_start(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Table {
/// `moq_archive::table::impl-Table::payload`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn payload(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f17_payload(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Table {
/// `moq_archive::table::impl-Table::entry`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn entry(&self, a0: usize) -> Option<Entry> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T23_Option = mir::f18_entry(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Entry(rt::field::<_, T24_Entry>(&it, 1, 0), core::marker::PhantomData)) } } }
}
}

impl Table {
/// `moq_archive::table::impl-Table::frame`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn frame(&self, a0: usize) -> Option<Frame> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T25_Option = mir::f19_frame(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Frame(rt::field::<_, T26_Frame>(&it, 1, 0), core::marker::PhantomData)) } } }
}
}

impl Table {
/// `moq_archive::table::impl-Table::is_recorded`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_recorded(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f20_is_recorded(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Table {
/// `moq_archive::table::impl-Table::skip`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn skip(&self, a0: usize) -> Option<Run> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T27_Option = mir::f21_skip(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Run(rt::field::<_, T22_Run>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Policy {
/// `moq_archive::cut::impl-Policy::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: u64, a2: u64, a3: u64) -> Policy {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Policy(mir::f22_new(a0, a1, a2, a3), core::marker::PhantomData) }
}
}

impl Arrival {
/// `moq_archive::cut::impl-Arrival::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64) -> Arrival {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Arrival(mir::f23_new(a0, a1, a2, a3, a4), core::marker::PhantomData) }
}
}

impl Cutter {
/// `moq_archive::cut::impl-Cutter::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: Policy) -> Cutter {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Cutter(core::cell::UnsafeCell::new(mir::f24_new(a0.0)), core::marker::PhantomData) }
}
}

impl Cutter {
/// `moq_archive::cut::impl-Cutter::held`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn held(&self) -> u128 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f25_held(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Cutter {
/// `moq_archive::cut::impl-Cutter::push`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn push(&mut self, a0: Arrival) -> Result<bool, Held> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T33_Result = mir::f26_push(core::ptr::from_mut(self).cast::<u8>(), a0.0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, bool>(&it, 0, 1)), _ => Err(Held__from_mir(rt::field::<_, T34_Held>(&it, 1, 1))) } } }
}
}

impl Cutter {
/// `moq_archive::cut::impl-Cutter::close`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn close(&mut self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f27_close(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Cutter {
/// `moq_archive::cut::impl-Cutter::is_due`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_due(&self, a0: u64) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f28_is_due(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Cutter {
/// `moq_archive::cut::impl-Cutter::written`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn written(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f29_written(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u32, a1: u64, a2: usize) -> Loader {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Loader(core::cell::UnsafeCell::new(mir::f30_new(a0, a1, a2)), core::marker::PhantomData) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn len(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f31_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::loading`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn loading(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f32_loading(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::used`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn used(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f33_used(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::ask`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn ask(&mut self, a0: Start, a1: u64, a2: bool) -> Ask {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Ask__from_mir(mir::f34_ask(core::ptr::from_mut(self).cast::<u8>(), a0.0, a1, a2)) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::evict`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn evict(&mut self) -> Option<Start> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T39_Option = mir::f35_evict(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Start(rt::field::<_, T8_Start>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::next`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn next(&mut self) -> Next {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Next__from_mir(mir::f36_next(core::ptr::from_mut(self).cast::<u8>())) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::loaded`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn loaded(&mut self, a0: Start, a1: u64) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f37_loaded(core::ptr::from_mut(self).cast::<u8>(), a0.0, a1) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::forget`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn forget(&mut self, a0: Start) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f38_forget(core::ptr::from_mut(self).cast::<u8>(), a0.0) }
}
}

impl Prefix {
/// `moq_archive::writes::impl-Prefix::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: Stage, a1: u64) -> Prefix {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Prefix(mir::f39_new(Stage__into_mir(a0), a1), core::marker::PhantomData) }
}
}

impl Prefix {
/// `moq_archive::writes::impl-Prefix::stage`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn stage(&self) -> Stage {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Stage__from_mir(mir::f40_stage(core::ptr::from_ref(self).cast_mut().cast::<u8>())) }
}
}

impl Prefix {
/// `moq_archive::writes::impl-Prefix::reached`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn reached(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f41_reached(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Archive {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Archive(core::cell::UnsafeCell::new(mir::f42_new()), core::marker::PhantomData) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::durable`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn durable(&self) -> Prefix {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Prefix(mir::f43_durable(core::ptr::from_ref(self).cast_mut().cast::<u8>()), core::marker::PhantomData) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::listed`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn listed(&self) -> Prefix {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Prefix(mir::f44_listed(core::ptr::from_ref(self).cast_mut().cast::<u8>()), core::marker::PhantomData) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::end`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn end(&self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T21_Option = mir::f45_end(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::reader`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn reader(&self) -> Reader {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Reader__from_mir(mir::f46_reader(core::ptr::from_ref(self).cast_mut().cast::<u8>())) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::is_running`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_running(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f47_is_running(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::write_info`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn write_info(&mut self) -> Result<(), Forbidden> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T45_Result = mir::f48_write_info(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(Forbidden__from_mir(rt::field::<_, T46_Forbidden>(&it, 1, 0))) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::write_media`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn write_media(&mut self, a0: u64) -> Result<(), Forbidden> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T45_Result = mir::f49_write_media(core::ptr::from_mut(self).cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(Forbidden__from_mir(rt::field::<_, T46_Forbidden>(&it, 1, 0))) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::write_end`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn write_end(&mut self, a0: u64) -> Result<(), Forbidden> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T45_Result = mir::f50_write_end(core::ptr::from_mut(self).cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(Forbidden__from_mir(rt::field::<_, T46_Forbidden>(&it, 1, 0))) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::write_broadcast_end`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn write_broadcast_end(&mut self) -> Result<(), Forbidden> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T45_Result = mir::f51_write_broadcast_end(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(Forbidden__from_mir(rt::field::<_, T46_Forbidden>(&it, 1, 0))) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::list`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn list(&mut self, a0: Prefix) -> Result<(), Forbidden> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T45_Result = mir::f52_list(core::ptr::from_mut(self).cast::<u8>(), a0.0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(Forbidden__from_mir(rt::field::<_, T46_Forbidden>(&it, 1, 0))) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::crash`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn crash(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f53_crash(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::restart`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn restart(&mut self, a0: bool) -> Result<(), Forbidden> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T45_Result = mir::f54_restart(core::ptr::from_mut(self).cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(Forbidden__from_mir(rt::field::<_, T46_Forbidden>(&it, 1, 0))) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::open`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn open(&mut self) -> Result<(), Forbidden> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T45_Result = mir::f55_open(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(Forbidden__from_mir(rt::field::<_, T46_Forbidden>(&it, 1, 0))) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::refresh`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn refresh(&mut self) -> Reader {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Reader__from_mir(mir::f56_refresh(core::ptr::from_mut(self).cast::<u8>())) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::close`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn close(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f57_close(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Index {
/// `moq_archive::index::impl-Index::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: usize) -> Index {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Index(core::cell::UnsafeCell::new(mir::f58_new(a0)), core::marker::PhantomData) }
}
}

impl Index {
/// `moq_archive::index::impl-Index::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn len(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f59_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Index {
/// `moq_archive::index::impl-Index::known`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn known(&self) -> Option<Start> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T39_Option = mir::f60_known(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Start(rt::field::<_, T8_Start>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Index {
/// `moq_archive::index::impl-Index::newest`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn newest(&self) -> Option<Start> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T39_Option = mir::f61_newest(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Start(rt::field::<_, T8_Start>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Index {
/// `moq_archive::index::impl-Index::contains`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn contains(&self, a0: &Start) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f62_contains(core::ptr::from_ref(self).cast_mut().cast::<u8>(), core::ptr::from_ref(a0).cast_mut().cast::<u8>()) }
}
}

impl Index {
/// `moq_archive::index::impl-Index::is_due`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_due(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f63_is_due(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Index {
/// `moq_archive::index::impl-Index::at`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn at(&self, a0: &Start) -> Option<Start> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T39_Option = mir::f64_at(core::ptr::from_ref(self).cast_mut().cast::<u8>(), core::ptr::from_ref(a0).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Start(rt::field::<_, T8_Start>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Index {
/// `moq_archive::index::impl-Index::add`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn add(&mut self, a0: Start) -> Result<bool, Rejected> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T50_Result = mir::f65_add(core::ptr::from_mut(self).cast::<u8>(), a0.0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, bool>(&it, 0, 1)), _ => Err(Rejected__from_mir(rt::field::<_, T51_Rejected>(&it, 1, 1))) } } }
}
}

impl Index {
/// `moq_archive::index::impl-Index::reconcile`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn reconcile(&mut self, a0: Option<Start>, a1: &[Start]) -> Result<bool, Rejected> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T50_Result = mir::f66_reconcile(core::ptr::from_mut(self).cast::<u8>(), match a0 { None => T39_Option::v0(), Some(it) => T39_Option::v1(it.0) }, T52_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, bool>(&it, 0, 1)), _ => Err(Rejected__from_mir(rt::field::<_, T51_Rejected>(&it, 1, 1))) } } }
}
}

impl Index {
/// `moq_archive::index::impl-Index::prune`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn prune(&mut self, a0: &Start, a1: &[Start], a2: bool) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f67_prune(core::ptr::from_mut(self).cast::<u8>(), core::ptr::from_ref(a0).cast_mut().cast::<u8>(), T52_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() }, a2) }
}
}

impl Skips {
/// `moq_archive::index::impl-Skips::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: usize) -> Skips {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Skips(core::cell::UnsafeCell::new(mir::f68_new(a0)), core::marker::PhantomData) }
}
}

impl Skips {
/// `moq_archive::index::impl-Skips::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn len(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f69_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Skips {
/// `moq_archive::index::impl-Skips::record`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn record(&mut self, a0: &[Run]) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f70_record(core::ptr::from_mut(self).cast::<u8>(), T67_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}
}

/// `moq_archive::cases::keys_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn keys_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f71_keys_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_archive::cases::folded_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn folded_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f72_folded_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_archive::cases::tables_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn tables_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f73_tables_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_archive::cases::indexes_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn indexes_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f74_indexes_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_archive::cases::writes_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn writes_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f75_writes_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_archive::cases::loads_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn loads_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f76_loads_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_archive::cases::cuts_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn cuts_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f77_cuts_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_archive::key::Key`. It has no invariant, so any value will do.
pub enum Key {
    BroadcastEnd,
    Track { track: Vec<u8>, name: Name },
    Skip { track: Vec<u8>, sequence: u64 },
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Key__into_mir(it: Key) -> mir::T6_Key {
    match it {
        Key::BroadcastEnd => T6_Key::v0(),
        Key::Track { track: f0, name: f1 } => T6_Key::v1({ let (block, capacity, len) = rt::vec_parts(f0); T1_Vec { f0: T2_Header { f0: block, f1: capacity, f2: len }, f1: T3_Global {} } }, Name__into_mir(f1)),
        Key::Skip { track: f0, sequence: f1 } => T6_Key::v2({ let (block, capacity, len) = rt::vec_parts(f0); T1_Vec { f0: T2_Header { f0: block, f1: capacity, f2: len }, f1: T3_Global {} } }, f1),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Key__from_mir(it: mir::T6_Key) -> Key {
    match rt::Enum::variant_of(&it) {
        0 => Key::BroadcastEnd,
        1 => Key::Track { track: { let it = rt::field::<_, T1_Vec>(&it, 1, rt::pick(4, 8)).f0; rt::vec_from(it.f0, it.f1, it.f2) }, name: Name__from_mir(rt::field::<_, T7_Name>(&it, 1, rt::pick(16, 32))) },
        2 => Key::Skip { track: { let it = rt::field::<_, T1_Vec>(&it, 2, rt::pick(4, 8)).f0; rt::vec_from(it.f0, it.f1, it.f2) }, sequence: rt::field::<_, u64>(&it, 2, rt::pick(16, 32)) },
        _ => rt::unreachable(),
    }
}

/// `moq_archive::key::Refused`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Refused {
    Path,
    Id,
    Track,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Refused__into_mir(it: Refused) -> mir::T9_Refused {
    match it {
        Refused::Path => T9_Refused::v0(),
        Refused::Id => T9_Refused::v1(),
        Refused::Track => T9_Refused::v2(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Refused__from_mir(it: mir::T9_Refused) -> Refused {
    match rt::Enum::variant_of(&it) {
        0 => Refused::Path,
        1 => Refused::Id,
        2 => Refused::Track,
        _ => rt::unreachable(),
    }
}

/// `moq_archive::key::Start`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Start(mir::T8_Start, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Start {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Start {}

/// `moq_archive::table::Table`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Table(core::cell::UnsafeCell<mir::T12_Table>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Table {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f78_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Table {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Table {}

/// `moq_archive::table::Broken`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Broken {
    Version,
    Table,
    Id,
    Sequence,
    Empty,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Broken__into_mir(it: Broken) -> mir::T20_Broken {
    match it {
        Broken::Version => T20_Broken::v0(),
        Broken::Table => T20_Broken::v1(),
        Broken::Id => T20_Broken::v2(),
        Broken::Sequence => T20_Broken::v3(),
        Broken::Empty => T20_Broken::v4(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Broken__from_mir(it: mir::T20_Broken) -> Broken {
    match rt::Enum::variant_of(&it) {
        0 => Broken::Version,
        1 => Broken::Table,
        2 => Broken::Id,
        3 => Broken::Sequence,
        4 => Broken::Empty,
        _ => rt::unreachable(),
    }
}

/// `moq_archive::table::Frame`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Frame(mir::T26_Frame, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Frame {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Frame {}

/// `moq_archive::table::Entry`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Entry(mir::T24_Entry, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Entry {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Entry {}

/// `moq_archive::table::Run`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Run(mir::T22_Run, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Run {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Run {}

/// `moq_archive::cut::Policy`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Policy(mir::T28_Policy, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Policy {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Policy {}

/// `moq_archive::cut::Arrival`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Arrival(mir::T29_Arrival, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Arrival {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Arrival {}

/// `moq_archive::cut::Cutter`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Cutter(core::cell::UnsafeCell<mir::T30_Cutter>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Cutter {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f79_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Cutter {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Cutter {}

/// `moq_archive::cut::Held`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Held {
    Wait,
    TooLarge,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Held__into_mir(it: Held) -> mir::T34_Held {
    match it {
        Held::Wait => T34_Held::v0(),
        Held::TooLarge => T34_Held::v1(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Held__from_mir(it: mir::T34_Held) -> Held {
    match rt::Enum::variant_of(&it) {
        0 => Held::Wait,
        1 => Held::TooLarge,
        _ => rt::unreachable(),
    }
}

/// `moq_archive::loader::Loader`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Loader(core::cell::UnsafeCell<mir::T35_Loader>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Loader {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f80_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Loader {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Loader {}

/// `moq_archive::loader::Ask`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Ask {
    Ready,
    Wait,
    TooLarge,
    Full,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Ask__into_mir(it: Ask) -> mir::T38_Ask {
    match it {
        Ask::Ready => T38_Ask::v0(),
        Ask::Wait => T38_Ask::v1(),
        Ask::TooLarge => T38_Ask::v2(),
        Ask::Full => T38_Ask::v3(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Ask__from_mir(it: mir::T38_Ask) -> Ask {
    match rt::Enum::variant_of(&it) {
        0 => Ask::Ready,
        1 => Ask::Wait,
        2 => Ask::TooLarge,
        3 => Ask::Full,
        _ => rt::unreachable(),
    }
}

/// `moq_archive::loader::Next`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Next {
    Idle,
    Evict(Start),
    Read(Start),
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Next__into_mir(it: Next) -> mir::T40_Next {
    match it {
        Next::Idle => T40_Next::v0(),
        Next::Evict(f0) => T40_Next::v1(f0.0),
        Next::Read(f0) => T40_Next::v2(f0.0),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Next__from_mir(it: mir::T40_Next) -> Next {
    match rt::Enum::variant_of(&it) {
        0 => Next::Idle,
        1 => Next::Evict(Start(rt::field::<_, T8_Start>(&it, 1, 8), core::marker::PhantomData)),
        2 => Next::Read(Start(rt::field::<_, T8_Start>(&it, 2, 8), core::marker::PhantomData)),
        _ => rt::unreachable(),
    }
}

/// `moq_archive::writes::Prefix`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Prefix(mir::T42_Prefix, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Prefix {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Prefix {}

/// `moq_archive::writes::Stage`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Stage {
    Empty,
    Info,
    Media,
    TrackEnd,
    BroadcastEnd,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Stage__into_mir(it: Stage) -> mir::T41_Stage {
    match it {
        Stage::Empty => T41_Stage::v0(),
        Stage::Info => T41_Stage::v1(),
        Stage::Media => T41_Stage::v2(),
        Stage::TrackEnd => T41_Stage::v3(),
        Stage::BroadcastEnd => T41_Stage::v4(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Stage__from_mir(it: mir::T41_Stage) -> Stage {
    match rt::Enum::variant_of(&it) {
        0 => Stage::Empty,
        1 => Stage::Info,
        2 => Stage::Media,
        3 => Stage::TrackEnd,
        4 => Stage::BroadcastEnd,
        _ => rt::unreachable(),
    }
}

/// `moq_archive::writes::Archive`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Archive(core::cell::UnsafeCell<mir::T43_Archive>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Archive {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f81_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Archive {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Archive {}

/// `moq_archive::writes::Reader`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Reader {
    Closed,
    Following,
    Ended(u64),
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Reader__into_mir(it: Reader) -> mir::T44_Reader {
    match it {
        Reader::Closed => T44_Reader::v0(),
        Reader::Following => T44_Reader::v1(),
        Reader::Ended(f0) => T44_Reader::v2(f0),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Reader__from_mir(it: mir::T44_Reader) -> Reader {
    match rt::Enum::variant_of(&it) {
        0 => Reader::Closed,
        1 => Reader::Following,
        2 => Reader::Ended(rt::field::<_, u64>(&it, 2, 8)),
        _ => rt::unreachable(),
    }
}

/// `moq_archive::writes::Forbidden`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Forbidden {
    Order,
    Hidden,
    Conflict,
    Listing,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Forbidden__into_mir(it: Forbidden) -> mir::T46_Forbidden {
    match it {
        Forbidden::Order => T46_Forbidden::v0(),
        Forbidden::Hidden => T46_Forbidden::v1(),
        Forbidden::Conflict => T46_Forbidden::v2(),
        Forbidden::Listing => T46_Forbidden::v3(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Forbidden__from_mir(it: mir::T46_Forbidden) -> Forbidden {
    match rt::Enum::variant_of(&it) {
        0 => Forbidden::Order,
        1 => Forbidden::Hidden,
        2 => Forbidden::Conflict,
        3 => Forbidden::Listing,
        _ => rt::unreachable(),
    }
}

/// `moq_archive::index::Index`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Index(core::cell::UnsafeCell<mir::T47_Index>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Index {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f82_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Index {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Index {}

/// `moq_archive::index::Rejected`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Rejected {
    Full,
    Unsorted,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Rejected__into_mir(it: Rejected) -> mir::T51_Rejected {
    match it {
        Rejected::Full => T51_Rejected::v0(),
        Rejected::Unsorted => T51_Rejected::v1(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Rejected__from_mir(it: mir::T51_Rejected) -> Rejected {
    match rt::Enum::variant_of(&it) {
        0 => Rejected::Full,
        1 => Rejected::Unsorted,
        _ => rt::unreachable(),
    }
}

/// `moq_archive::index::Skips`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Skips(core::cell::UnsafeCell<mir::T53_Skips>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Skips {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f83_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Skips {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Skips {}

/// `moq_archive::key::Name`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Name {
    Info,
    End,
    Object(Start),
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Name__into_mir(it: Name) -> mir::T7_Name {
    match it {
        Name::Info => T7_Name::v0(),
        Name::End => T7_Name::v1(),
        Name::Object(f0) => T7_Name::v2(f0.0),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Name__from_mir(it: mir::T7_Name) -> Name {
    match rt::Enum::variant_of(&it) {
        0 => Name::Info,
        1 => Name::End,
        2 => Name::Object(Start(rt::field::<_, T8_Start>(&it, 2, 8), core::marker::PhantomData)),
        _ => rt::unreachable(),
    }
}
