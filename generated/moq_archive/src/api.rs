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

/// `moq_archive::key::write_key`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn write_key(a0: Key) -> Result<Vec<u8>, Refused> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T10_Result = mir::f3_write_key(Key__into_mir(a0)); match rt::Enum::variant_of(&it) { 0 => Ok({ let it = rt::field::<_, T1_Vec>(&it, 0, 0).f0; rt::vec_from(it.f0, it.f1, it.f2) }), _ => Err(Refused__from_mir(rt::field::<_, T9_Refused>(&it, 1, rt::pick(4, 8)))) } } }
}

impl Start {
/// `moq_archive::key::impl-Start::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: u64) -> Result<Start, Refused> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T11_Result = mir::f4_new(a0, a1); match rt::Enum::variant_of(&it) { 0 => Ok(Start(rt::field::<_, T8_Start>(&it, 0, 8), core::marker::PhantomData)), _ => Err(Refused__from_mir(rt::field::<_, T9_Refused>(&it, 1, 1))) } } }
}
}

impl Start {
/// `moq_archive::key::impl-Start::group`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn group(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f5_group(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Start {
/// `moq_archive::key::impl-Start::frame`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn frame(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f6_frame(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

/// `moq_archive::table::decode`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn decode(a0: &[u8], a1: bool) -> Result<Table, Broken> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T12_Result = mir::f7_decode(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1); match rt::Enum::variant_of(&it) { 0 => Ok(Table(core::cell::UnsafeCell::new(rt::field::<_, T13_Table>(&it, 0, 0)), core::marker::PhantomData)), _ => Err(Broken__from_mir(rt::field::<_, T21_Broken>(&it, 1, 0))) } } }
}

impl Frame {
/// `moq_archive::table::impl-Frame::timestamp`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn timestamp(&self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T22_Option = mir::f8_timestamp(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Frame {
/// `moq_archive::table::impl-Frame::start`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn start(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f9_start(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Frame {
/// `moq_archive::table::impl-Frame::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn len(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f10_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Entry {
/// `moq_archive::table::impl-Entry::sequence`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn sequence(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f11_sequence(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Entry {
/// `moq_archive::table::impl-Entry::end`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn end(&self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T22_Option = mir::f12_end(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Entry {
/// `moq_archive::table::impl-Entry::frames`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn frames(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f13_frames(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Run {
/// `moq_archive::table::impl-Run::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: u64) -> Run {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Run(mir::f14_new(a0, a1), core::marker::PhantomData) }
}
}

impl Run {
/// `moq_archive::table::impl-Run::start`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn start(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f15_start(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Run {
/// `moq_archive::table::impl-Run::end`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn end(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f16_end(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Table {
/// `moq_archive::table::impl-Table::frame_start`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn frame_start(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f17_frame_start(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Table {
/// `moq_archive::table::impl-Table::payload`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn payload(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f18_payload(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Table {
/// `moq_archive::table::impl-Table::entry`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn entry(&self, a0: usize) -> Option<Entry> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T24_Option = mir::f19_entry(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Entry(rt::field::<_, T25_Entry>(&it, 1, 0), core::marker::PhantomData)) } } }
}
}

impl Table {
/// `moq_archive::table::impl-Table::frame`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn frame(&self, a0: usize) -> Option<Frame> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T26_Option = mir::f20_frame(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Frame(rt::field::<_, T27_Frame>(&it, 1, 0), core::marker::PhantomData)) } } }
}
}

impl Table {
/// `moq_archive::table::impl-Table::is_recorded`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_recorded(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f21_is_recorded(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Table {
/// `moq_archive::table::impl-Table::skip`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn skip(&self, a0: usize) -> Option<Run> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T28_Option = mir::f22_skip(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Run(rt::field::<_, T23_Run>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

/// `moq_archive::table::decode_skips`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn decode_skips(a0: &[u8]) -> Result<SkipRecord, Broken> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T29_Result = mir::f23_decode_skips(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => Ok(SkipRecord(core::cell::UnsafeCell::new(rt::field::<_, T30_SkipRecord>(&it, 0, 0)), core::marker::PhantomData)), _ => Err(Broken__from_mir(rt::field::<_, T21_Broken>(&it, 1, rt::pick(4, 8)))) } } }
}

impl SkipRecord {
/// `moq_archive::table::impl-SkipRecord::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn len(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f24_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl SkipRecord {
/// `moq_archive::table::impl-SkipRecord::get`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn get(&self, a0: usize) -> Option<Run> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T28_Option = mir::f25_get(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Run(rt::field::<_, T23_Run>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Policy {
/// `moq_archive::cut::impl-Policy::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: u64, a2: u64, a3: u64) -> Policy {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Policy(mir::f26_new(a0, a1, a2, a3), core::marker::PhantomData) }
}
}

impl Arrival {
/// `moq_archive::cut::impl-Arrival::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: u64, a2: u64, a3: u64, a4: u64) -> Arrival {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Arrival(mir::f27_new(a0, a1, a2, a3, a4), core::marker::PhantomData) }
}
}

impl Cutter {
/// `moq_archive::cut::impl-Cutter::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: Policy) -> Cutter {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Cutter(core::cell::UnsafeCell::new(mir::f28_new(a0.0)), core::marker::PhantomData) }
}
}

impl Cutter {
/// `moq_archive::cut::impl-Cutter::held`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn held(&self) -> u128 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f29_held(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Cutter {
/// `moq_archive::cut::impl-Cutter::frames`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn frames(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f30_frames(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Cutter {
/// `moq_archive::cut::impl-Cutter::push`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn push(&mut self, a0: Arrival) -> Result<bool, Held> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T36_Result = mir::f31_push(core::ptr::from_mut(self).cast::<u8>(), a0.0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, bool>(&it, 0, 1)), _ => Err(Held__from_mir(rt::field::<_, T37_Held>(&it, 1, 1))) } } }
}
}

impl Cutter {
/// `moq_archive::cut::impl-Cutter::close`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn close(&mut self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f32_close(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Cutter {
/// `moq_archive::cut::impl-Cutter::is_due`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_due(&self, a0: u64) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f33_is_due(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0) }
}
}

impl Cutter {
/// `moq_archive::cut::impl-Cutter::written`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn written(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f34_written(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u32, a1: u64, a2: usize) -> Loader {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Loader(core::cell::UnsafeCell::new(mir::f35_new(a0, a1, a2)), core::marker::PhantomData) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn len(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f36_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::loading`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn loading(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f37_loading(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::used`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn used(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f38_used(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::ask`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn ask(&mut self, a0: Start, a1: u64, a2: bool) -> Ask {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Ask__from_mir(mir::f39_ask(core::ptr::from_mut(self).cast::<u8>(), a0.0, a1, a2)) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::evict`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn evict(&mut self) -> Option<Start> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T42_Option = mir::f40_evict(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Start(rt::field::<_, T8_Start>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::next`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn next(&mut self) -> Next {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Next__from_mir(mir::f41_next(core::ptr::from_mut(self).cast::<u8>())) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::loaded`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn loaded(&mut self, a0: Start, a1: u64) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f42_loaded(core::ptr::from_mut(self).cast::<u8>(), a0.0, a1) }
}
}

impl Loader {
/// `moq_archive::loader::impl-Loader::forget`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn forget(&mut self, a0: Start) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f43_forget(core::ptr::from_mut(self).cast::<u8>(), a0.0) }
}
}

impl Prefix {
/// `moq_archive::writes::impl-Prefix::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: Stage, a1: u64) -> Prefix {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Prefix(mir::f44_new(Stage__into_mir(a0), a1), core::marker::PhantomData) }
}
}

impl Prefix {
/// `moq_archive::writes::impl-Prefix::stage`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn stage(&self) -> Stage {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Stage__from_mir(mir::f45_stage(core::ptr::from_ref(self).cast_mut().cast::<u8>())) }
}
}

impl Prefix {
/// `moq_archive::writes::impl-Prefix::reached`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn reached(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f46_reached(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Archive {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Archive(core::cell::UnsafeCell::new(mir::f47_new()), core::marker::PhantomData) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::durable`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn durable(&self) -> Prefix {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Prefix(mir::f48_durable(core::ptr::from_ref(self).cast_mut().cast::<u8>()), core::marker::PhantomData) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::listed`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn listed(&self) -> Prefix {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Prefix(mir::f49_listed(core::ptr::from_ref(self).cast_mut().cast::<u8>()), core::marker::PhantomData) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::end`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn end(&self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T22_Option = mir::f50_end(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::reader`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn reader(&self) -> Reader {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Reader__from_mir(mir::f51_reader(core::ptr::from_ref(self).cast_mut().cast::<u8>())) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::is_running`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_running(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f52_is_running(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::write_info`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn write_info(&mut self) -> Result<(), Forbidden> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T48_Result = mir::f53_write_info(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(Forbidden__from_mir(rt::field::<_, T49_Forbidden>(&it, 1, 0))) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::write_media`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn write_media(&mut self, a0: u64) -> Result<(), Forbidden> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T48_Result = mir::f54_write_media(core::ptr::from_mut(self).cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(Forbidden__from_mir(rt::field::<_, T49_Forbidden>(&it, 1, 0))) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::write_end`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn write_end(&mut self, a0: u64) -> Result<(), Forbidden> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T48_Result = mir::f55_write_end(core::ptr::from_mut(self).cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(Forbidden__from_mir(rt::field::<_, T49_Forbidden>(&it, 1, 0))) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::write_broadcast_end`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn write_broadcast_end(&mut self) -> Result<(), Forbidden> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T48_Result = mir::f56_write_broadcast_end(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(Forbidden__from_mir(rt::field::<_, T49_Forbidden>(&it, 1, 0))) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::list`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn list(&mut self, a0: Prefix) -> Result<(), Forbidden> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T48_Result = mir::f57_list(core::ptr::from_mut(self).cast::<u8>(), a0.0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(Forbidden__from_mir(rt::field::<_, T49_Forbidden>(&it, 1, 0))) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::crash`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn crash(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f58_crash(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::restart`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn restart(&mut self, a0: bool) -> Result<(), Forbidden> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T48_Result = mir::f59_restart(core::ptr::from_mut(self).cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(Forbidden__from_mir(rt::field::<_, T49_Forbidden>(&it, 1, 0))) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::open`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn open(&mut self) -> Result<(), Forbidden> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T48_Result = mir::f60_open(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(Forbidden__from_mir(rt::field::<_, T49_Forbidden>(&it, 1, 0))) } } }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::refresh`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn refresh(&mut self) -> Reader {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Reader__from_mir(mir::f61_refresh(core::ptr::from_mut(self).cast::<u8>())) }
}
}

impl Archive {
/// `moq_archive::writes::impl-Archive::close`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn close(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f62_close(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Index {
/// `moq_archive::index::impl-Index::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: usize) -> Index {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Index(core::cell::UnsafeCell::new(mir::f63_new(a0)), core::marker::PhantomData) }
}
}

impl Index {
/// `moq_archive::index::impl-Index::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn len(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f64_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Index {
/// `moq_archive::index::impl-Index::known`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn known(&self) -> Option<Start> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T42_Option = mir::f65_known(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Start(rt::field::<_, T8_Start>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Index {
/// `moq_archive::index::impl-Index::newest`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn newest(&self) -> Option<Start> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T42_Option = mir::f66_newest(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Start(rt::field::<_, T8_Start>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Index {
/// `moq_archive::index::impl-Index::contains`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn contains(&self, a0: &Start) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f67_contains(core::ptr::from_ref(self).cast_mut().cast::<u8>(), core::ptr::from_ref(a0).cast_mut().cast::<u8>()) }
}
}

impl Index {
/// `moq_archive::index::impl-Index::is_due`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_due(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f68_is_due(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Index {
/// `moq_archive::index::impl-Index::at`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn at(&self, a0: &Start) -> Option<Start> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T42_Option = mir::f69_at(core::ptr::from_ref(self).cast_mut().cast::<u8>(), core::ptr::from_ref(a0).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Start(rt::field::<_, T8_Start>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Index {
/// `moq_archive::index::impl-Index::add`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn add(&mut self, a0: Start) -> Result<bool, Rejected> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T53_Result = mir::f70_add(core::ptr::from_mut(self).cast::<u8>(), a0.0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, bool>(&it, 0, 1)), _ => Err(Rejected__from_mir(rt::field::<_, T54_Rejected>(&it, 1, 1))) } } }
}
}

impl Index {
/// `moq_archive::index::impl-Index::reconcile`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn reconcile(&mut self, a0: Option<Start>, a1: &[Start]) -> Result<bool, Rejected> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T53_Result = mir::f71_reconcile(core::ptr::from_mut(self).cast::<u8>(), match a0 { None => T42_Option::v0(), Some(it) => T42_Option::v1(it.0) }, T55_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, bool>(&it, 0, 1)), _ => Err(Rejected__from_mir(rt::field::<_, T54_Rejected>(&it, 1, 1))) } } }
}
}

impl Index {
/// `moq_archive::index::impl-Index::prune`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn prune(&mut self, a0: &Start, a1: &[Start], a2: bool) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f72_prune(core::ptr::from_mut(self).cast::<u8>(), core::ptr::from_ref(a0).cast_mut().cast::<u8>(), T55_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() }, a2) }
}
}

impl Skips {
/// `moq_archive::index::impl-Skips::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: usize) -> Skips {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Skips(core::cell::UnsafeCell::new(mir::f73_new(a0)), core::marker::PhantomData) }
}
}

impl Skips {
/// `moq_archive::index::impl-Skips::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn len(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f74_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Skips {
/// `moq_archive::index::impl-Skips::record`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn record(&mut self, a0: &[Run]) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f75_record(core::ptr::from_mut(self).cast::<u8>(), T70_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}
}

impl Skips {
/// `moq_archive::index::impl-Skips::judge`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn judge(&self, a0: u64, a1: u64, a2: Option<&Table>, a3: Option<&Table>) -> Verdict {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Verdict(core::cell::UnsafeCell::new(mir::f76_judge(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0, a1, match a2 { None => T71_Option::v0(), Some(it) => T71_Option::v1(core::ptr::from_ref(it).cast_mut().cast::<u8>()) }, match a3 { None => T71_Option::v0(), Some(it) => T71_Option::v1(core::ptr::from_ref(it).cast_mut().cast::<u8>()) })), core::marker::PhantomData) }
}
}

impl Verdict {
/// `moq_archive::index::impl-Verdict::fate`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn fate(&self, a0: u64) -> Fate {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Fate__from_mir(mir::f77_fate(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0)) }
}
}

/// `moq_archive::cases::keys_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn keys_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f78_keys_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_archive::cases::folded_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn folded_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f79_folded_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_archive::cases::tables_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn tables_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f80_tables_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_archive::cases::indexes_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn indexes_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f81_indexes_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_archive::cases::writes_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn writes_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f82_writes_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_archive::cases::loads_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn loads_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f83_loads_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_archive::cases::cuts_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn cuts_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f84_cuts_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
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
pub struct Table(core::cell::UnsafeCell<mir::T13_Table>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Table {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f85_drop(self.0.get().cast()) }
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
unsafe fn Broken__into_mir(it: Broken) -> mir::T21_Broken {
    match it {
        Broken::Version => T21_Broken::v0(),
        Broken::Table => T21_Broken::v1(),
        Broken::Id => T21_Broken::v2(),
        Broken::Sequence => T21_Broken::v3(),
        Broken::Empty => T21_Broken::v4(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Broken__from_mir(it: mir::T21_Broken) -> Broken {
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
pub struct Frame(mir::T27_Frame, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Frame {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Frame {}

/// `moq_archive::table::Entry`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Entry(mir::T25_Entry, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Entry {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Entry {}

/// `moq_archive::table::Run`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Run(mir::T23_Run, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Run {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Run {}

/// `moq_archive::table::SkipRecord`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct SkipRecord(core::cell::UnsafeCell<mir::T30_SkipRecord>, core::marker::PhantomData<(*mut (),)>);

impl Drop for SkipRecord {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f86_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for SkipRecord {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for SkipRecord {}

/// `moq_archive::cut::Policy`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Policy(mir::T31_Policy, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Policy {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Policy {}

/// `moq_archive::cut::Arrival`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Arrival(mir::T32_Arrival, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Arrival {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Arrival {}

/// `moq_archive::cut::Cutter`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Cutter(core::cell::UnsafeCell<mir::T33_Cutter>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Cutter {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f87_drop(self.0.get().cast()) }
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
unsafe fn Held__into_mir(it: Held) -> mir::T37_Held {
    match it {
        Held::Wait => T37_Held::v0(),
        Held::TooLarge => T37_Held::v1(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Held__from_mir(it: mir::T37_Held) -> Held {
    match rt::Enum::variant_of(&it) {
        0 => Held::Wait,
        1 => Held::TooLarge,
        _ => rt::unreachable(),
    }
}

/// `moq_archive::loader::Loader`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Loader(core::cell::UnsafeCell<mir::T38_Loader>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Loader {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f88_drop(self.0.get().cast()) }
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
unsafe fn Ask__into_mir(it: Ask) -> mir::T41_Ask {
    match it {
        Ask::Ready => T41_Ask::v0(),
        Ask::Wait => T41_Ask::v1(),
        Ask::TooLarge => T41_Ask::v2(),
        Ask::Full => T41_Ask::v3(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Ask__from_mir(it: mir::T41_Ask) -> Ask {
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
unsafe fn Next__into_mir(it: Next) -> mir::T43_Next {
    match it {
        Next::Idle => T43_Next::v0(),
        Next::Evict(f0) => T43_Next::v1(f0.0),
        Next::Read(f0) => T43_Next::v2(f0.0),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Next__from_mir(it: mir::T43_Next) -> Next {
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
pub struct Prefix(mir::T45_Prefix, core::marker::PhantomData<(*mut (),)>);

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
unsafe fn Stage__into_mir(it: Stage) -> mir::T44_Stage {
    match it {
        Stage::Empty => T44_Stage::v0(),
        Stage::Info => T44_Stage::v1(),
        Stage::Media => T44_Stage::v2(),
        Stage::TrackEnd => T44_Stage::v3(),
        Stage::BroadcastEnd => T44_Stage::v4(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Stage__from_mir(it: mir::T44_Stage) -> Stage {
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
pub struct Archive(core::cell::UnsafeCell<mir::T46_Archive>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Archive {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f89_drop(self.0.get().cast()) }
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
unsafe fn Reader__into_mir(it: Reader) -> mir::T47_Reader {
    match it {
        Reader::Closed => T47_Reader::v0(),
        Reader::Following => T47_Reader::v1(),
        Reader::Ended(f0) => T47_Reader::v2(f0),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Reader__from_mir(it: mir::T47_Reader) -> Reader {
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
unsafe fn Forbidden__into_mir(it: Forbidden) -> mir::T49_Forbidden {
    match it {
        Forbidden::Order => T49_Forbidden::v0(),
        Forbidden::Hidden => T49_Forbidden::v1(),
        Forbidden::Conflict => T49_Forbidden::v2(),
        Forbidden::Listing => T49_Forbidden::v3(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Forbidden__from_mir(it: mir::T49_Forbidden) -> Forbidden {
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
pub struct Index(core::cell::UnsafeCell<mir::T50_Index>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Index {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f90_drop(self.0.get().cast()) }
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
unsafe fn Rejected__into_mir(it: Rejected) -> mir::T54_Rejected {
    match it {
        Rejected::Full => T54_Rejected::v0(),
        Rejected::Unsorted => T54_Rejected::v1(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Rejected__from_mir(it: mir::T54_Rejected) -> Rejected {
    match rt::Enum::variant_of(&it) {
        0 => Rejected::Full,
        1 => Rejected::Unsorted,
        _ => rt::unreachable(),
    }
}

/// `moq_archive::index::Skips`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Skips(core::cell::UnsafeCell<mir::T56_Skips>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Skips {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f91_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Skips {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Skips {}

/// `moq_archive::index::Verdict`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Verdict(core::cell::UnsafeCell<mir::T72_Verdict>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Verdict {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f92_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Verdict {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Verdict {}

/// `moq_archive::index::Fate`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Fate {
    Unknown,
    Skipped(Run),
    Lost(Run),
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Fate__into_mir(it: Fate) -> mir::T74_Fate {
    match it {
        Fate::Unknown => T74_Fate::v0(),
        Fate::Skipped(f0) => T74_Fate::v1(f0.0),
        Fate::Lost(f0) => T74_Fate::v2(f0.0),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Fate__from_mir(it: mir::T74_Fate) -> Fate {
    match rt::Enum::variant_of(&it) {
        0 => Fate::Unknown,
        1 => Fate::Skipped(Run(rt::field::<_, T23_Run>(&it, 1, 8), core::marker::PhantomData)),
        2 => Fate::Lost(Run(rt::field::<_, T23_Run>(&it, 2, 8), core::marker::PhantomData)),
        _ => rt::unreachable(),
    }
}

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
