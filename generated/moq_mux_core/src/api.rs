// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

/// `moq_mux_core::annexb::after_start_code`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn after_start_code(a0: &[u8]) -> Result<Option<usize>, NalError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T1_Result = mir::f0_after_start_code(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => Ok({ let it: T2_Option = rt::field::<_, T2_Option>(&it, 0, 0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, usize>(&it, 1, rt::pick(4, 8))) } }), _ => Err(NalError__from_mir(rt::field::<_, T3_NalError>(&it, 1, rt::pick(4, 8)))) } } }
}

/// `moq_mux_core::annexb::find_start_code`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn find_start_code(a0: &[u8]) -> Option<StartCode> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T4_Option = mir::f1_find_start_code(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(StartCode(rt::field::<_, T5_StartCode>(&it, 1, rt::pick(4, 8)), core::marker::PhantomData)) } } }
}

/// `moq_mux_core::annexb::from_length_prefixed`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn from_length_prefixed(a0: &[u8], a1: usize, a2: Option<&[u8]>) -> Result<Vec<u8>, NalError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T7_Result = mir::f2_from_length_prefixed(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1, match a2 { None => T6_Option::v0(), Some(it) => T6_Option::v1(T0_RefSlice { f1: it.len(), f0: it.as_ptr().cast_mut().cast() }) }); match rt::Enum::variant_of(&it) { 0 => Ok({ let it = rt::field::<_, T8_Vec>(&it, 0, 0).f0; rt::vec_from(it.f0, it.f1, it.f2) }), _ => Err(NalError__from_mir(rt::field::<_, T3_NalError>(&it, 1, rt::pick(4, 8)))) } } }
}

impl Codec {
/// `moq_mux_core::annexb::impl-Codec::delimiter`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn delimiter(self) -> u8 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f3_delimiter(Codec__into_mir(self)) }
}
}

impl Codec {
/// `moq_mux_core::annexb::impl-Codec::is_slice`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_slice(self, a0: u8) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f4_is_slice(Codec__into_mir(self), a0) }
}
}

impl Codec {
/// `moq_mux_core::annexb::impl-Codec::of_parameter_set`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn of_parameter_set(a0: u8) -> Option<Codec> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T12_Option = mir::f5_of_parameter_set(a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Codec__from_mir(rt::field::<_, T11_Codec>(&it, 1, 0))) } } }
}
}

impl Codec {
/// `moq_mux_core::annexb::impl-Codec::unit_type`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn unit_type(self, a0: u8) -> u8 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f6_unit_type(Codec__into_mir(self), a0) }
}
}

impl SeiMessage {
/// `moq_mux_core::annexb::impl-SeiMessage::kind`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn kind(self) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f7_kind(self.0) }
}
}

impl SeiMessage {
/// `moq_mux_core::annexb::impl-SeiMessage::payload`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn payload(self) -> Span {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Span(mir::f8_payload(self.0), core::marker::PhantomData) }
}
}

impl Span {
/// `moq_mux_core::annexb::impl-Span::end`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn end(self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f9_end(self.0) }
}
}

impl Span {
/// `moq_mux_core::annexb::impl-Span::start`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn start(self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f10_start(self.0) }
}
}

impl StartCode {
/// `moq_mux_core::annexb::impl-StartCode::at`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn at(self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f11_at(self.0) }
}
}

impl StartCode {
/// `moq_mux_core::annexb::impl-StartCode::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn len(self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f12_len(self.0) }
}
}

/// `moq_mux_core::annexb::is_config_record`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_config_record(a0: &[u8]) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f13_is_config_record(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_mux_core::annexb::next_prefixed`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn next_prefixed(a0: &[u8], a1: usize) -> Result<Option<Span>, NalError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T15_Result = mir::f14_next_prefixed(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1); match rt::Enum::variant_of(&it) { 0 => Ok({ let it: T16_Option = rt::field::<_, T16_Option>(&it, 0, 0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Span(rt::field::<_, T14_Span>(&it, 1, rt::pick(4, 8)), core::marker::PhantomData)) } }), _ => Err(NalError__from_mir(rt::field::<_, T3_NalError>(&it, 1, rt::pick(4, 8)))) } } }
}

/// `moq_mux_core::annexb::next_sei`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn next_sei(a0: &[u8]) -> Option<SeiMessage> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T17_Option = mir::f15_next_sei(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(SeiMessage(rt::field::<_, T13_SeiMessage>(&it, 1, rt::pick(4, 8)), core::marker::PhantomData)) } } }
}

/// `moq_mux_core::annexb::next_unit`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn next_unit(a0: &[u8], a1: bool) -> Result<Option<Span>, NalError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T15_Result = mir::f16_next_unit(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1); match rt::Enum::variant_of(&it) { 0 => Ok({ let it: T16_Option = rt::field::<_, T16_Option>(&it, 0, 0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Span(rt::field::<_, T14_Span>(&it, 1, rt::pick(4, 8)), core::marker::PhantomData)) } }), _ => Err(NalError__from_mir(rt::field::<_, T3_NalError>(&it, 1, rt::pick(4, 8)))) } } }
}

/// `moq_mux_core::annexb::rbsp`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn rbsp(a0: &[u8], a1: usize) -> Option<Vec<u8>> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T18_Option = mir::f17_rbsp(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let it = rt::field::<_, T8_Vec>(&it, 1, 0).f0; rt::vec_from(it.f0, it.f1, it.f2) }) } } }
}

/// `moq_mux_core::annexb::rbsp_prefix`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn rbsp_prefix(a0: &[u8], a1: usize) -> Vec<u8> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f18_rbsp_prefix(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1).f0; rt::vec_from(it.f0, it.f1, it.f2) } }
}

/// `moq_mux_core::annexb::to_length_prefixed`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn to_length_prefixed(a0: &[u8]) -> Result<Vec<u8>, NalError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T7_Result = mir::f19_to_length_prefixed(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => Ok({ let it = rt::field::<_, T8_Vec>(&it, 0, 0).f0; rt::vec_from(it.f0, it.f1, it.f2) }), _ => Err(NalError__from_mir(rt::field::<_, T3_NalError>(&it, 1, rt::pick(4, 8)))) } } }
}

/// `moq_mux_core::av1::find_sequence_header`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn find_sequence_header(a0: &[u8]) -> Option<Span> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T16_Option = mir::f20_find_sequence_header(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Span(rt::field::<_, T14_Span>(&it, 1, rt::pick(4, 8)), core::marker::PhantomData)) } } }
}

impl Splitter {
/// `moq_mux_core::av1::impl-Splitter::flush`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn flush(&mut self, a0: Timestamp) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f21_flush(core::ptr::from_mut(self).cast::<u8>(), a0.0) }
}
}

impl Splitter {
/// `moq_mux_core::av1::impl-Splitter::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Splitter {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Splitter(core::cell::UnsafeCell::new(mir::f22_new()), core::marker::PhantomData) }
}
}

impl Splitter {
/// `moq_mux_core::av1::impl-Splitter::next`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn next(&mut self) -> Option<TemporalUnit> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T26_Option = mir::f23_next(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(TemporalUnit(core::cell::UnsafeCell::new(rt::field::<_, T27_TemporalUnit>(&it, 1, 0)), core::marker::PhantomData)) } } }
}
}

impl Splitter {
/// `moq_mux_core::av1::impl-Splitter::push`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn push(&mut self, a0: &[u8], a1: Timestamp) -> Result<(), ObuError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T28_Result = mir::f24_push(core::ptr::from_mut(self).cast::<u8>(), T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1.0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(ObuError__from_mir(rt::field::<_, T29_ObuError>(&it, 1, 0))) } } }
}
}

impl Splitter {
/// `moq_mux_core::av1::impl-Splitter::reset`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn reset(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f25_reset(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl TemporalUnit {
/// `moq_mux_core::av1::impl-TemporalUnit::at`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn at(&self) -> Timestamp {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Timestamp(mir::f26_at(core::ptr::from_ref(self).cast_mut().cast::<u8>()), core::marker::PhantomData) }
}
}

impl TemporalUnit {
/// `moq_mux_core::av1::impl-TemporalUnit::bytes`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn bytes(&self) -> &[u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f27_bytes(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

impl TemporalUnit {
/// `moq_mux_core::av1::impl-TemporalUnit::is_keyframe`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_keyframe(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f28_is_keyframe(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

/// `moq_mux_core::av1::is_av1c`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_av1c(a0: &[u8]) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f29_is_av1c(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_mux_core::av1::lead`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn lead(a0: &[u8], a1: usize) -> Lead {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Lead__from_mir(mir::f30_lead(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1)) }
}

/// `moq_mux_core::av1::next_obu`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn next_obu(a0: &[u8]) -> Result<Option<usize>, ObuError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T31_Result = mir::f31_next_obu(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => Ok({ let it: T2_Option = rt::field::<_, T2_Option>(&it, 0, 0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, usize>(&it, 1, rt::pick(4, 8))) } }), _ => Err(ObuError__from_mir(rt::field::<_, T29_ObuError>(&it, 1, rt::pick(4, 8)))) } } }
}

impl Edit {
/// `moq_mux_core::edit::impl-Edit::decode`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn decode(self, a0: i64) -> Result<i64, EditOverflow> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T36_Result = mir::f32_decode(self.0, a0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, i64>(&it, 0, 8)), _ => Err(EditOverflow(rt::field::<_, T37_EditOverflow>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Edit {
/// `moq_mux_core::edit::impl-Edit::delay`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn delay(self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f33_delay(self.0) }
}
}

impl Edit {
/// `moq_mux_core::edit::impl-Edit::end`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn end(self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T33_Option = mir::f34_end(self.0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Edit {
/// `moq_mux_core::edit::impl-Edit::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: &[EditEntry], a1: u32, a2: u32, a3: Option<u16>) -> Result<Edit, EditOverflow> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T40_Result = mir::f35_new(T38_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, a1, a2, match a3 { None => T39_Option::v0(), Some(it) => T39_Option::v1(it) }); match rt::Enum::variant_of(&it) { 0 => Ok(Edit(rt::field::<_, T32_Edit>(&it, 0, 0), core::marker::PhantomData)), _ => Err(EditOverflow(rt::field::<_, T37_EditOverflow>(&it, 1, 0), core::marker::PhantomData)) } } }
}
}

impl Edit {
/// `moq_mux_core::edit::impl-Edit::present`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn present(self, a0: u64) -> Result<Option<u64>, EditOverflow> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T41_Result = mir::f36_present(self.0, a0); match rt::Enum::variant_of(&it) { 0 => Ok({ let it: T33_Option = rt::field::<_, T33_Option>(&it, 0, 0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } }), _ => Err(EditOverflow(rt::field::<_, T37_EditOverflow>(&it, 1, 0), core::marker::PhantomData)) } } }
}
}

impl Edit {
/// `moq_mux_core::edit::impl-Edit::problem`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn problem(self) -> Option<EditProblem> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T34_Option = mir::f37_problem(self.0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(EditProblem__from_mir(rt::field::<_, T35_EditProblem>(&it, 1, 0))) } } }
}
}

impl EditEntry {
/// `moq_mux_core::edit::impl-EditEntry::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: Option<u64>, a2: bool) -> EditEntry {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { EditEntry(mir::f38_new(a0, match a1 { None => T33_Option::v0(), Some(it) => T33_Option::v1(it) }, a2), core::marker::PhantomData) }
}
}

impl BoxHeader {
/// `moq_mux_core::fmp4::impl-BoxHeader::kind`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn kind(self) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f39_kind(self.0) }
}
}

impl BoxHeader {
/// `moq_mux_core::fmp4::impl-BoxHeader::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn len(self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f40_len(self.0) }
}
}

impl BoxHeader {
/// `moq_mux_core::fmp4::impl-BoxHeader::read`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn read(a0: &[u8]) -> Result<Option<BoxHeader>, FragmentError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T44_Result = mir::f41_read(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => Ok({ let it: T45_Option = rt::field::<_, T45_Option>(&it, 0, 0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(BoxHeader(rt::field::<_, T43_BoxHeader>(&it, 1, 0), core::marker::PhantomData)) } }), _ => Err(FragmentError__from_mir(rt::field::<_, T46_FragmentError>(&it, 1, 0))) } } }
}
}

impl BoxHeader {
/// `moq_mux_core::fmp4::impl-BoxHeader::size`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn size(self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T33_Option = mir::f42_size(self.0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Defaults {
/// `moq_mux_core::fmp4::impl-Defaults::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u32, a1: u32, a2: u32) -> Defaults {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Defaults(mir::f43_new(a0, a1, a2), core::marker::PhantomData) }
}
}

impl Fragment {
/// `moq_mux_core::fmp4::impl-Fragment::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn len(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f44_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Fragment {
/// `moq_mux_core::fmp4::impl-Fragment::read`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn read(a0: &[u8], a1: Option<Timestamp>, a2: Track) -> Result<Fragment, FragmentError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T50_Result = mir::f45_read(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, match a1 { None => T48_Option::v0(), Some(it) => T48_Option::v1(it.0) }, a2.0); match rt::Enum::variant_of(&it) { 0 => Ok(Fragment(core::cell::UnsafeCell::new(rt::field::<_, T51_Fragment>(&it, 0, 0)), core::marker::PhantomData)), _ => Err(FragmentError__from_mir(rt::field::<_, T46_FragmentError>(&it, 1, rt::pick(4, 8)))) } } }
}
}

impl Fragment {
/// `moq_mux_core::fmp4::impl-Fragment::sample`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn sample(&self, a0: usize) -> Option<Sample> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T54_Option = mir::f46_sample(core::ptr::from_ref(self).cast_mut().cast::<u8>(), a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Sample(rt::field::<_, T55_Sample>(&it, 1, 0), core::marker::PhantomData)) } } }
}
}

impl Sample {
/// `moq_mux_core::fmp4::impl-Sample::at`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn at(self) -> Timestamp {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Timestamp(mir::f47_at(self.0), core::marker::PhantomData) }
}
}

impl Sample {
/// `moq_mux_core::fmp4::impl-Sample::duration`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn duration(self) -> Option<Timestamp> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T48_Option = mir::f48_duration(self.0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Timestamp(rt::field::<_, T19_Timestamp>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Sample {
/// `moq_mux_core::fmp4::impl-Sample::is_keyframe`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_keyframe(self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f49_is_keyframe(self.0) }
}
}

impl Sample {
/// `moq_mux_core::fmp4::impl-Sample::payload`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn payload(self) -> Span {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Span(mir::f50_payload(self.0), core::marker::PhantomData) }
}
}

impl Track {
/// `moq_mux_core::fmp4::impl-Track::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: Timescale, a1: bool, a2: Defaults) -> Track {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Track(mir::f51_new(a0.0, a1, a2.0), core::marker::PhantomData) }
}
}

impl Offset {
/// `moq_mux_core::time::impl-Offset::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: i64) -> Offset {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Offset(mir::f52_new(a0), core::marker::PhantomData) }
}
}

impl Offset {
/// `moq_mux_core::time::impl-Offset::shift`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn shift(self, a0: Timestamp) -> Result<Timestamp, ShiftError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T57_Result = mir::f53_shift(self.0, a0.0); match rt::Enum::variant_of(&it) { 0 => Ok(Timestamp(rt::field::<_, T19_Timestamp>(&it, 0, 8), core::marker::PhantomData)), _ => Err(ShiftError__from_mir(rt::field::<_, T58_ShiftError>(&it, 1, 1))) } } }
}
}

impl Timescale {
/// `moq_mux_core::time::impl-Timescale::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64) -> Option<Timescale> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T59_Option = mir::f54_new(a0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Timescale(rt::field::<_, T20_Timescale>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Timescale {
/// `moq_mux_core::time::impl-Timescale::units`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn units(self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f55_units(self.0) }
}
}

impl Timestamp {
/// `moq_mux_core::time::impl-Timestamp::exact_ticks`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn exact_ticks(self, a0: Timescale) -> Result<u32, DurationError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T60_Result = mir::f56_exact_ticks(self.0, a0.0); match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, u32>(&it, 0, 4)), _ => Err(DurationError__from_mir(rt::field::<_, T61_DurationError>(&it, 1, 1))) } } }
}
}

impl Timestamp {
/// `moq_mux_core::time::impl-Timestamp::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: Timescale) -> Option<Timestamp> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T48_Option = mir::f57_new(a0, a1.0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Timestamp(rt::field::<_, T19_Timestamp>(&it, 1, 8), core::marker::PhantomData)) } } }
}
}

impl Timestamp {
/// `moq_mux_core::time::impl-Timestamp::scale`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn scale(self) -> Timescale {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Timescale(mir::f58_scale(self.0), core::marker::PhantomData) }
}
}

impl Timestamp {
/// `moq_mux_core::time::impl-Timestamp::ticks`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn ticks(self, a0: Timescale) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T33_Option = mir::f59_ticks(self.0, a0.0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Timestamp {
/// `moq_mux_core::time::impl-Timestamp::value`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn value(self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f60_value(self.0) }
}
}

/// `moq_mux_core::cases::annexb`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn annexb(a0: &[u8]) -> Vec<u8> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f61_annexb(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }).f0; rt::vec_from(it.f0, it.f1, it.f2) } }
}

/// `moq_mux_core::cases::av1`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn av1(a0: &[u8]) -> Vec<u8> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f62_av1(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }).f0; rt::vec_from(it.f0, it.f1, it.f2) } }
}

/// `moq_mux_core::cases::fmp4`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn fmp4(a0: &[u8]) -> Vec<u8> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f63_fmp4(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }).f0; rt::vec_from(it.f0, it.f1, it.f2) } }
}

/// `moq_mux_core::cases::times`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn times(a0: &[u8]) -> Vec<u8> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f64_times(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }).f0; rt::vec_from(it.f0, it.f1, it.f2) } }
}

/// `moq_mux_core::annexb_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn annexb_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f65_annexb_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_mux_core::av1_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn av1_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f66_av1_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_mux_core::fmp4_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn fmp4_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f67_fmp4_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_mux_core::times_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn times_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f68_times_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `moq_mux_core::annexb::NalError`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum NalError {
    MissingStartCode,
    InvalidStartCode,
    InvalidLengthSize,
    Truncated,
    TooLarge,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn NalError__into_mir(it: NalError) -> mir::T3_NalError {
    match it {
        NalError::MissingStartCode => T3_NalError::v0(),
        NalError::InvalidStartCode => T3_NalError::v1(),
        NalError::InvalidLengthSize => T3_NalError::v2(),
        NalError::Truncated => T3_NalError::v3(),
        NalError::TooLarge => T3_NalError::v4(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn NalError__from_mir(it: mir::T3_NalError) -> NalError {
    match rt::Enum::variant_of(&it) {
        0 => NalError::MissingStartCode,
        1 => NalError::InvalidStartCode,
        2 => NalError::InvalidLengthSize,
        3 => NalError::Truncated,
        4 => NalError::TooLarge,
        _ => rt::unreachable(),
    }
}

/// `moq_mux_core::annexb::StartCode`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct StartCode(mir::T5_StartCode, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for StartCode {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for StartCode {}

/// `moq_mux_core::annexb::Codec`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Codec {
    H264,
    H265,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Codec__into_mir(it: Codec) -> mir::T11_Codec {
    match it {
        Codec::H264 => T11_Codec::v0(),
        Codec::H265 => T11_Codec::v1(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Codec__from_mir(it: mir::T11_Codec) -> Codec {
    match rt::Enum::variant_of(&it) {
        0 => Codec::H264,
        1 => Codec::H265,
        _ => rt::unreachable(),
    }
}

/// `moq_mux_core::annexb::SeiMessage`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct SeiMessage(mir::T13_SeiMessage, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for SeiMessage {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for SeiMessage {}

/// `moq_mux_core::annexb::Span`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Span(mir::T14_Span, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Span {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Span {}

/// `moq_mux_core::av1::Splitter`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Splitter(core::cell::UnsafeCell<mir::T21_Splitter>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Splitter {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f69_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Splitter {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Splitter {}

/// `moq_mux_core::time::Timestamp`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Timestamp(mir::T19_Timestamp, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Timestamp {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Timestamp {}

/// `moq_mux_core::av1::TemporalUnit`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct TemporalUnit(core::cell::UnsafeCell<mir::T27_TemporalUnit>, core::marker::PhantomData<(*mut (),)>);

impl Drop for TemporalUnit {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f70_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for TemporalUnit {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for TemporalUnit {}

/// `moq_mux_core::av1::ObuError`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum ObuError {
    SizeTooLarge,
    Header,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn ObuError__into_mir(it: ObuError) -> mir::T29_ObuError {
    match it {
        ObuError::SizeTooLarge => T29_ObuError::v0(),
        ObuError::Header => T29_ObuError::v1(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn ObuError__from_mir(it: mir::T29_ObuError) -> ObuError {
    match rt::Enum::variant_of(&it) {
        0 => ObuError::SizeTooLarge,
        1 => ObuError::Header,
        _ => rt::unreachable(),
    }
}

/// `moq_mux_core::av1::Lead`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Lead {
    Short(usize),
    Carries(Span),
    Lacks(usize),
    Unreadable,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Lead__into_mir(it: Lead) -> mir::T30_Lead {
    match it {
        Lead::Short(f0) => T30_Lead::v0(f0),
        Lead::Carries(f0) => T30_Lead::v1(f0.0),
        Lead::Lacks(f0) => T30_Lead::v2(f0),
        Lead::Unreadable => T30_Lead::v3(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Lead__from_mir(it: mir::T30_Lead) -> Lead {
    match rt::Enum::variant_of(&it) {
        0 => Lead::Short(rt::field::<_, usize>(&it, 0, rt::pick(4, 8))),
        1 => Lead::Carries(Span(rt::field::<_, T14_Span>(&it, 1, rt::pick(4, 8)), core::marker::PhantomData)),
        2 => Lead::Lacks(rt::field::<_, usize>(&it, 2, rt::pick(4, 8))),
        3 => Lead::Unreadable,
        _ => rt::unreachable(),
    }
}

/// `moq_mux_core::edit::Edit`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Edit(mir::T32_Edit, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Edit {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Edit {}

/// `moq_mux_core::edit::EditOverflow`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct EditOverflow(mir::T37_EditOverflow, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for EditOverflow {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for EditOverflow {}

/// `moq_mux_core::edit::EditEntry`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct EditEntry(mir::T42_EditEntry, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for EditEntry {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for EditEntry {}

/// `moq_mux_core::edit::EditProblem`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum EditProblem {
    NoMedia,
    Splice,
    Rate,
    MovieTimescale,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn EditProblem__into_mir(it: EditProblem) -> mir::T35_EditProblem {
    match it {
        EditProblem::NoMedia => T35_EditProblem::v0(),
        EditProblem::Splice => T35_EditProblem::v1(),
        EditProblem::Rate => T35_EditProblem::v2(),
        EditProblem::MovieTimescale => T35_EditProblem::v3(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn EditProblem__from_mir(it: mir::T35_EditProblem) -> EditProblem {
    match rt::Enum::variant_of(&it) {
        0 => EditProblem::NoMedia,
        1 => EditProblem::Splice,
        2 => EditProblem::Rate,
        3 => EditProblem::MovieTimescale,
        _ => rt::unreachable(),
    }
}

/// `moq_mux_core::fmp4::BoxHeader`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct BoxHeader(mir::T43_BoxHeader, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for BoxHeader {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for BoxHeader {}

/// `moq_mux_core::fmp4::FragmentError`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum FragmentError {
    Malformed,
    BoxTooLarge,
    TooManySamples,
    NoMoof,
    NoMdat,
    NoTraf,
    NoTfdt,
    NoSamples,
    BaseDataOffset,
    DataOffset,
    EmptySample,
    SampleOutOfBounds,
    NoDuration,
    TimeOverflow,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn FragmentError__into_mir(it: FragmentError) -> mir::T46_FragmentError {
    match it {
        FragmentError::Malformed => T46_FragmentError::v0(),
        FragmentError::BoxTooLarge => T46_FragmentError::v1(),
        FragmentError::TooManySamples => T46_FragmentError::v2(),
        FragmentError::NoMoof => T46_FragmentError::v3(),
        FragmentError::NoMdat => T46_FragmentError::v4(),
        FragmentError::NoTraf => T46_FragmentError::v5(),
        FragmentError::NoTfdt => T46_FragmentError::v6(),
        FragmentError::NoSamples => T46_FragmentError::v7(),
        FragmentError::BaseDataOffset => T46_FragmentError::v8(),
        FragmentError::DataOffset => T46_FragmentError::v9(),
        FragmentError::EmptySample => T46_FragmentError::v10(),
        FragmentError::SampleOutOfBounds => T46_FragmentError::v11(),
        FragmentError::NoDuration => T46_FragmentError::v12(),
        FragmentError::TimeOverflow => T46_FragmentError::v13(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn FragmentError__from_mir(it: mir::T46_FragmentError) -> FragmentError {
    match rt::Enum::variant_of(&it) {
        0 => FragmentError::Malformed,
        1 => FragmentError::BoxTooLarge,
        2 => FragmentError::TooManySamples,
        3 => FragmentError::NoMoof,
        4 => FragmentError::NoMdat,
        5 => FragmentError::NoTraf,
        6 => FragmentError::NoTfdt,
        7 => FragmentError::NoSamples,
        8 => FragmentError::BaseDataOffset,
        9 => FragmentError::DataOffset,
        10 => FragmentError::EmptySample,
        11 => FragmentError::SampleOutOfBounds,
        12 => FragmentError::NoDuration,
        13 => FragmentError::TimeOverflow,
        _ => rt::unreachable(),
    }
}

/// `moq_mux_core::fmp4::Defaults`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Defaults(mir::T47_Defaults, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Defaults {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Defaults {}

/// `moq_mux_core::fmp4::Fragment`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Fragment(core::cell::UnsafeCell<mir::T51_Fragment>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Fragment {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f71_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Fragment {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Fragment {}

/// `moq_mux_core::fmp4::Track`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Track(mir::T49_Track, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Track {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Track {}

/// `moq_mux_core::fmp4::Sample`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Sample(mir::T55_Sample, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Sample {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Sample {}

/// `moq_mux_core::time::Timescale`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Timescale(mir::T20_Timescale, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Timescale {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Timescale {}

/// `moq_mux_core::time::Offset`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Offset(mir::T56_Offset, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Offset {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Offset {}

/// `moq_mux_core::time::ShiftError`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum ShiftError {
    Unmappable,
    Overflow,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn ShiftError__into_mir(it: ShiftError) -> mir::T58_ShiftError {
    match it {
        ShiftError::Unmappable => T58_ShiftError::v0(),
        ShiftError::Overflow => T58_ShiftError::v1(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn ShiftError__from_mir(it: mir::T58_ShiftError) -> ShiftError {
    match rt::Enum::variant_of(&it) {
        0 => ShiftError::Unmappable,
        1 => ShiftError::Overflow,
        _ => rt::unreachable(),
    }
}

/// `moq_mux_core::time::DurationError`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum DurationError {
    TooSmall,
    Inexact,
    TooLarge,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn DurationError__into_mir(it: DurationError) -> mir::T61_DurationError {
    match it {
        DurationError::TooSmall => T61_DurationError::v0(),
        DurationError::Inexact => T61_DurationError::v1(),
        DurationError::TooLarge => T61_DurationError::v2(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn DurationError__from_mir(it: mir::T61_DurationError) -> DurationError {
    match rt::Enum::variant_of(&it) {
        0 => DurationError::TooSmall,
        1 => DurationError::Inexact,
        2 => DurationError::TooLarge,
        _ => rt::unreachable(),
    }
}
