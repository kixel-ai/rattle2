// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

impl<'a> Values<'a> {
/// `kodecs_rtmp_wire::amf0::impl-Values-a::decode`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn decode(a0: &'a [u8]) -> Result<Values<'a>, Amf0Error> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T1_Result = mir::f0_decode(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => Ok(Values(rt::field::<_, T2_Values>(&it, 0, 0), core::marker::PhantomData)), _ => Err(Amf0Error__from_mir(rt::field::<_, T3_Amf0Error>(&it, 1, rt::pick(4, 8)))) } } }
}
}

impl<'a> Values<'a> {
/// `kodecs_rtmp_wire::amf0::impl-Values-a::len`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn len(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f1_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl<'a> Values<'a> {
/// `kodecs_rtmp_wire::amf0::impl-Values-a::next`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn next(&mut self) -> Result<Option<Value<'a>>, Amf0Error> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T4_Result = mir::f2_next(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => Ok({ let it: T5_Option = rt::field::<_, T5_Option>(&it, 0, 0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Value__from_mir(rt::field::<_, T6_Value>(&it, 1, 0))) } }), _ => Err(Amf0Error__from_mir(rt::field::<_, T3_Amf0Error>(&it, 1, 1))) } } }
}
}

impl<'a> Properties<'a> {
/// `kodecs_rtmp_wire::amf0::impl-Properties-a::next`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn next(&mut self) -> Result<Option<Property<'a>>, Amf0Error> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T9_Result = mir::f3_next(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => Ok({ let it: T10_Option = rt::field::<_, T10_Option>(&it, 0, 0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Property(rt::field::<_, T11_Property>(&it, 1, 0), core::marker::PhantomData)) } }), _ => Err(Amf0Error__from_mir(rt::field::<_, T3_Amf0Error>(&it, 1, 0))) } } }
}
}

impl<'a> Properties<'a> {
/// `kodecs_rtmp_wire::amf0::impl-Properties-a::get`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn get(self, a0: &str) -> Result<Option<Value<'a>>, Amf0Error> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T4_Result = mir::f4_get(self.0, T7_RefStr { f0: T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut() } }); match rt::Enum::variant_of(&it) { 0 => Ok({ let it: T5_Option = rt::field::<_, T5_Option>(&it, 0, 0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Value__from_mir(rt::field::<_, T6_Value>(&it, 1, 0))) } }), _ => Err(Amf0Error__from_mir(rt::field::<_, T3_Amf0Error>(&it, 1, 1))) } } }
}
}

impl<'a> Property<'a> {
/// `kodecs_rtmp_wire::amf0::impl-Property-a::name`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn name(&self) -> &'a str {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f5_name(core::ptr::from_ref(self).cast_mut().cast::<u8>()).f0; core::str::from_utf8_unchecked(core::slice::from_raw_parts(it.f0, it.f1)) } }
}
}

impl<'a> Property<'a> {
/// `kodecs_rtmp_wire::amf0::impl-Property-a::value`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn value(&self) -> Value<'a> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Value__from_mir(mir::f6_value(core::ptr::from_ref(self).cast_mut().cast::<u8>())) }
}
}

/// `kodecs_rtmp_wire::amf0::encode`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn encode(a0: Value<'_>, a1: usize, a2: &mut Vec<u8>) -> Result<(), EncodeError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { let mut lent_a2 = { let (block, capacity, len) = rt::vec_parts(core::mem::take(a2)); T12_Vec { f0: T13_Header { f0: block, f1: capacity, f2: len }, f1: T14_Global {} } }; let result = mir::f7_encode(Value__into_mir(a0), a1, (&raw mut lent_a2).cast::<u8>()); *a2 = { let it = lent_a2.f0; rt::vec_from(it.f0, it.f1, it.f2) }; { let it: T15_Result = result; match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, ()>(&it, 0, 0)), _ => Err(EncodeError__from_mir(rt::field::<_, T16_EncodeError>(&it, 1, 0))) } } }
}

impl Handshake {
/// `kodecs_rtmp_wire::handshake::impl-Handshake::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: Side, a1: &[u8]) -> Option<Handshake> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T18_Option = mir::f8_new(Side__into_mir(a0), T0_RefSlice { f1: a1.len(), f0: a1.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Handshake(core::cell::UnsafeCell::new(rt::field::<_, T19_Handshake>(&it, 1, 0)), core::marker::PhantomData)) } } }
}
}

impl Handshake {
/// `kodecs_rtmp_wire::handshake::impl-Handshake::start`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn start(&mut self, a0: &mut Vec<u8>) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { let mut lent_a0 = { let (block, capacity, len) = rt::vec_parts(core::mem::take(a0)); T12_Vec { f0: T13_Header { f0: block, f1: capacity, f2: len }, f1: T14_Global {} } }; let result = mir::f9_start(core::ptr::from_mut(self).cast::<u8>(), (&raw mut lent_a0).cast::<u8>()); *a0 = { let it = lent_a0.f0; rt::vec_from(it.f0, it.f1, it.f2) }; result }
}
}

impl Handshake {
/// `kodecs_rtmp_wire::handshake::impl-Handshake::process`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn process(&mut self, a0: &[u8], a1: &mut Vec<u8>) -> Result<bool, HandshakeError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { let mut lent_a1 = { let (block, capacity, len) = rt::vec_parts(core::mem::take(a1)); T12_Vec { f0: T13_Header { f0: block, f1: capacity, f2: len }, f1: T14_Global {} } }; let result = mir::f10_process(core::ptr::from_mut(self).cast::<u8>(), T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }, (&raw mut lent_a1).cast::<u8>()); *a1 = { let it = lent_a1.f0; rt::vec_from(it.f0, it.f1, it.f2) }; { let it: T21_Result = result; match rt::Enum::variant_of(&it) { 0 => Ok(rt::field::<_, bool>(&it, 0, 1)), _ => Err(HandshakeError__from_mir(rt::field::<_, T22_HandshakeError>(&it, 1, 1))) } } }
}
}

impl Handshake {
/// `kodecs_rtmp_wire::handshake::impl-Handshake::remaining`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn remaining(&self) -> &[u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f11_remaining(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

impl Decoder {
/// `kodecs_rtmp_wire::chunk::impl-Decoder::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Decoder {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Decoder(core::cell::UnsafeCell::new(mir::f12_new()), core::marker::PhantomData) }
}
}

impl Decoder {
/// `kodecs_rtmp_wire::chunk::impl-Decoder::next`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn next(&mut self, a0: &[u8]) -> Result<Option<Message>, ChunkError> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T27_Result = mir::f13_next(core::ptr::from_mut(self).cast::<u8>(), T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => Ok({ let it: T28_Option = rt::field::<_, T28_Option>(&it, 0, rt::pick(4, 8)); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Message(core::cell::UnsafeCell::new(rt::field::<_, T29_Message>(&it, 1, 0)), core::marker::PhantomData)) } }), _ => Err(ChunkError__from_mir(rt::field::<_, T30_ChunkError>(&it, 1, 4))) } } }
}
}

impl Decoder {
/// `kodecs_rtmp_wire::chunk::impl-Decoder::set_max_chunk`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn set_max_chunk(&mut self, a0: usize) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f14_set_max_chunk(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Decoder {
/// `kodecs_rtmp_wire::chunk::impl-Decoder::max_chunk`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn max_chunk(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f15_max_chunk(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Decoder {
/// `kodecs_rtmp_wire::chunk::impl-Decoder::abort`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn abort(&mut self, a0: u32) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f16_abort(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Message {
/// `kodecs_rtmp_wire::chunk::impl-Message::timestamp`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn timestamp(&self) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f17_timestamp(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Message {
/// `kodecs_rtmp_wire::chunk::impl-Message::kind`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn kind(&self) -> u8 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f18_kind(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Message {
/// `kodecs_rtmp_wire::chunk::impl-Message::stream`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn stream(&self) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f19_stream(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Message {
/// `kodecs_rtmp_wire::chunk::impl-Message::data`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn data(&self) -> &[u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f20_data(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

impl<'a> Outgoing<'a> {
/// `kodecs_rtmp_wire::serializer::impl-Outgoing-a::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u32, a1: u8, a2: u32, a3: &'a [u8]) -> Outgoing<'a> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Outgoing(mir::f21_new(a0, a1, a2, T0_RefSlice { f1: a3.len(), f0: a3.as_ptr().cast_mut().cast() }), core::marker::PhantomData) }
}
}

impl Options {
/// `kodecs_rtmp_wire::serializer::impl-Options::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: bool, a1: bool) -> Options {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Options(mir::f22_new(a0, a1), core::marker::PhantomData) }
}
}

impl Encoder {
/// `kodecs_rtmp_wire::serializer::impl-Encoder::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Encoder {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Encoder(core::cell::UnsafeCell::new(mir::f23_new()), core::marker::PhantomData) }
}
}

impl Encoder {
/// `kodecs_rtmp_wire::serializer::impl-Encoder::set_max_chunk`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn set_max_chunk(&mut self, a0: u32, a1: u32, a2: &mut Vec<u8>) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { let mut lent_a2 = { let (block, capacity, len) = rt::vec_parts(core::mem::take(a2)); T12_Vec { f0: T13_Header { f0: block, f1: capacity, f2: len }, f1: T14_Global {} } }; let result = mir::f24_set_max_chunk(core::ptr::from_mut(self).cast::<u8>(), a0, a1, (&raw mut lent_a2).cast::<u8>()); *a2 = { let it = lent_a2.f0; rt::vec_from(it.f0, it.f1, it.f2) }; result }
}
}

impl Encoder {
/// `kodecs_rtmp_wire::serializer::impl-Encoder::encode`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn encode(&mut self, a0: Outgoing<'_>, a1: Options, a2: &mut Vec<u8>) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { let mut lent_a2 = { let (block, capacity, len) = rt::vec_parts(core::mem::take(a2)); T12_Vec { f0: T13_Header { f0: block, f1: capacity, f2: len }, f1: T14_Global {} } }; let result = mir::f25_encode(core::ptr::from_mut(self).cast::<u8>(), a0.0, a1.0, (&raw mut lent_a2).cast::<u8>()); *a2 = { let it = lent_a2.f0; rt::vec_from(it.f0, it.f1, it.f2) }; result }
}
}

/// `kodecs_rtmp_wire::cases::amf0`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn amf0(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f26_amf0(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `kodecs_rtmp_wire::cases::amf0_encoded`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn amf0_encoded(a0: &[u8]) -> Option<Trace> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T38_Option = mir::f27_amf0_encoded(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Trace(core::cell::UnsafeCell::new(rt::field::<_, T37_Trace>(&it, 1, 0)), core::marker::PhantomData)) } } }
}

/// `kodecs_rtmp_wire::cases::handshake`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn handshake(a0: &[u8]) -> Option<Trace> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T38_Option = mir::f28_handshake(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Trace(core::cell::UnsafeCell::new(rt::field::<_, T37_Trace>(&it, 1, 0)), core::marker::PhantomData)) } } }
}

/// `kodecs_rtmp_wire::cases::chunks`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn chunks(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f29_chunks(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

/// `kodecs_rtmp_wire::cases::serializer`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn serializer(a0: &[u8]) -> Trace {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Trace(core::cell::UnsafeCell::new(mir::f30_serializer(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() })), core::marker::PhantomData) }
}

impl Trace {
/// `kodecs_rtmp_wire::cases::impl-Trace::bytes`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn bytes(&self) -> &[u8] {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f31_bytes(core::ptr::from_ref(self).cast_mut().cast::<u8>()); core::slice::from_raw_parts(it.f0.cast::<u8>(), it.f1) } }
}
}

/// `kodecs_rtmp_wire::cases::amf0_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn amf0_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f32_amf0_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `kodecs_rtmp_wire::cases::handshake_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn handshake_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f33_handshake_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `kodecs_rtmp_wire::cases::chunks_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn chunks_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f34_chunks_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `kodecs_rtmp_wire::cases::serializer_cases`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn serializer_cases(a0: &[u8]) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f35_serializer_cases(T0_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `kodecs_rtmp_wire::amf0::Values`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Values<'a>(mir::T2_Values, core::marker::PhantomData<(*mut (), fn(&'a ()) -> &'a (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Send for Values<'a> {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Sync for Values<'a> {}

/// `kodecs_rtmp_wire::amf0::Amf0Error`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Amf0Error {
    MaxDepthExceeded,
    UnknownMarker(u8),
    UnexpectedEof,
    InvalidString,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Amf0Error__into_mir(it: Amf0Error) -> mir::T3_Amf0Error {
    match it {
        Amf0Error::MaxDepthExceeded => T3_Amf0Error::v0(),
        Amf0Error::UnknownMarker(f0) => T3_Amf0Error::v1(f0),
        Amf0Error::UnexpectedEof => T3_Amf0Error::v2(),
        Amf0Error::InvalidString => T3_Amf0Error::v3(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Amf0Error__from_mir(it: mir::T3_Amf0Error) -> Amf0Error {
    match rt::Enum::variant_of(&it) {
        0 => Amf0Error::MaxDepthExceeded,
        1 => Amf0Error::UnknownMarker(rt::field::<_, u8>(&it, 1, 1)),
        2 => Amf0Error::UnexpectedEof,
        3 => Amf0Error::InvalidString,
        _ => rt::unreachable(),
    }
}

/// `kodecs_rtmp_wire::amf0::Value`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Value<'a> {
    Number(u64),
    Boolean(bool),
    Utf8String(&'a str),
    Object(Properties<'a>),
    StrictArray(Values<'a>),
    Null,
    Undefined,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Value__into_mir<'a>(it: Value<'a>) -> mir::T6_Value {
    match it {
        Value::Number(f0) => T6_Value::v0(f0),
        Value::Boolean(f0) => T6_Value::v1(f0),
        Value::Utf8String(f0) => T6_Value::v2(T7_RefStr { f0: T0_RefSlice { f1: f0.len(), f0: f0.as_ptr().cast_mut() } }),
        Value::Object(f0) => T6_Value::v3(f0.0),
        Value::StrictArray(f0) => T6_Value::v4(f0.0),
        Value::Null => T6_Value::v5(),
        Value::Undefined => T6_Value::v6(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Value__from_mir<'a>(it: mir::T6_Value) -> Value<'a> {
    match rt::Enum::variant_of(&it) {
        0 => Value::Number(rt::field::<_, u64>(&it, 0, 8)),
        1 => Value::Boolean(rt::field::<_, bool>(&it, 1, 1)),
        2 => Value::Utf8String({ let it = rt::field::<_, T7_RefStr>(&it, 2, rt::pick(4, 8)).f0; core::str::from_utf8_unchecked(core::slice::from_raw_parts(it.f0, it.f1)) }),
        3 => Value::Object(Properties(rt::field::<_, T8_Properties>(&it, 3, rt::pick(4, 8)), core::marker::PhantomData)),
        4 => Value::StrictArray(Values(rt::field::<_, T2_Values>(&it, 4, rt::pick(4, 8)), core::marker::PhantomData)),
        5 => Value::Null,
        6 => Value::Undefined,
        _ => rt::unreachable(),
    }
}

/// `kodecs_rtmp_wire::amf0::Properties`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Properties<'a>(mir::T8_Properties, core::marker::PhantomData<(*mut (), fn(&'a ()) -> &'a (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Send for Properties<'a> {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Sync for Properties<'a> {}

/// `kodecs_rtmp_wire::amf0::Property`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Property<'a>(mir::T11_Property, core::marker::PhantomData<(*mut (), fn(&'a ()) -> &'a (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Send for Property<'a> {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Sync for Property<'a> {}

/// `kodecs_rtmp_wire::amf0::EncodeError`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum EncodeError {
    StringTooLong,
    Invalid(Amf0Error),
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn EncodeError__into_mir(it: EncodeError) -> mir::T16_EncodeError {
    match it {
        EncodeError::StringTooLong => T16_EncodeError::v0(),
        EncodeError::Invalid(f0) => T16_EncodeError::v1(Amf0Error__into_mir(f0)),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn EncodeError__from_mir(it: mir::T16_EncodeError) -> EncodeError {
    match rt::Enum::variant_of(&it) {
        0 => EncodeError::StringTooLong,
        1 => EncodeError::Invalid(Amf0Error__from_mir(rt::field::<_, T3_Amf0Error>(&it, 1, 0))),
        _ => rt::unreachable(),
    }
}

/// `kodecs_rtmp_wire::handshake::Handshake`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Handshake(core::cell::UnsafeCell<mir::T19_Handshake>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Handshake {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f36_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Handshake {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Handshake {}

/// `kodecs_rtmp_wire::handshake::Side`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum Side {
    Server,
    Client,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn Side__into_mir(it: Side) -> mir::T17_Side {
    match it {
        Side::Server => T17_Side::v0(),
        Side::Client => T17_Side::v1(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Side__from_mir(it: mir::T17_Side) -> Side {
    match rt::Enum::variant_of(&it) {
        0 => Side::Server,
        1 => Side::Client,
        _ => rt::unreachable(),
    }
}

/// `kodecs_rtmp_wire::handshake::HandshakeError`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum HandshakeError {
    BadVersion,
    Finished,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn HandshakeError__into_mir(it: HandshakeError) -> mir::T22_HandshakeError {
    match it {
        HandshakeError::BadVersion => T22_HandshakeError::v0(),
        HandshakeError::Finished => T22_HandshakeError::v1(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn HandshakeError__from_mir(it: mir::T22_HandshakeError) -> HandshakeError {
    match rt::Enum::variant_of(&it) {
        0 => HandshakeError::BadVersion,
        1 => HandshakeError::Finished,
        _ => rt::unreachable(),
    }
}

/// `kodecs_rtmp_wire::chunk::Decoder`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Decoder(core::cell::UnsafeCell<mir::T23_Decoder>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Decoder {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f37_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Decoder {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Decoder {}

/// `kodecs_rtmp_wire::chunk::Message`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Message(core::cell::UnsafeCell<mir::T29_Message>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Message {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f38_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Message {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Message {}

/// `kodecs_rtmp_wire::chunk::ChunkError`. It has no invariant, so any value will do.
#[derive(Clone, Copy)]
pub enum ChunkError {
    NoPreviousChunk(u32),
    ChunkStreamLimit,
    AssemblyLimit,
    InputLimit,
    InconsistentMessage(u32),
    Poisoned,
}

/// # Safety
/// Only MIR may have the result, which owns what the enum did.
#[inline]
unsafe fn ChunkError__into_mir(it: ChunkError) -> mir::T30_ChunkError {
    match it {
        ChunkError::NoPreviousChunk(f0) => T30_ChunkError::v0(f0),
        ChunkError::ChunkStreamLimit => T30_ChunkError::v1(),
        ChunkError::AssemblyLimit => T30_ChunkError::v2(),
        ChunkError::InputLimit => T30_ChunkError::v3(),
        ChunkError::InconsistentMessage(f0) => T30_ChunkError::v4(f0),
        ChunkError::Poisoned => T30_ChunkError::v5(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn ChunkError__from_mir(it: mir::T30_ChunkError) -> ChunkError {
    match rt::Enum::variant_of(&it) {
        0 => ChunkError::NoPreviousChunk(rt::field::<_, u32>(&it, 0, 4)),
        1 => ChunkError::ChunkStreamLimit,
        2 => ChunkError::AssemblyLimit,
        3 => ChunkError::InputLimit,
        4 => ChunkError::InconsistentMessage(rt::field::<_, u32>(&it, 4, 4)),
        5 => ChunkError::Poisoned,
        _ => rt::unreachable(),
    }
}

/// `kodecs_rtmp_wire::serializer::Outgoing`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Outgoing<'a>(mir::T31_Outgoing, core::marker::PhantomData<(*mut (), fn(&'a ()) -> &'a (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Send for Outgoing<'a> {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl<'a> Sync for Outgoing<'a> {}

/// `kodecs_rtmp_wire::serializer::Options`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Options(mir::T32_Options, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Options {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Options {}

/// `kodecs_rtmp_wire::serializer::Encoder`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Encoder(core::cell::UnsafeCell<mir::T33_Encoder>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Encoder {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f39_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Encoder {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Encoder {}

/// `kodecs_rtmp_wire::cases::Trace`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Trace(core::cell::UnsafeCell<mir::T37_Trace>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Trace {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f40_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Trace {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Trace {}
