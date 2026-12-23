// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]

use crate::mir::{self, *};
use crate::rt;

impl Time {
/// `facade::impl-Time::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: u32) -> Time {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Time(mir::f0_new(a0, a1), core::marker::PhantomData) }
}
}

impl Packet {
/// `facade::impl-Packet::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: bool) -> Packet {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Packet(mir::f1_new(a0, a1, a2, a3, a4, a5), core::marker::PhantomData) }
}
}

impl Packet {
/// `facade::impl-Packet::delivered`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn delivered(self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f2_delivered(self.0) }
}
}

impl Packet {
/// `facade::impl-Packet::delivered_time`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn delivered_time(self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f3_delivered_time(self.0) }
}
}

impl Packet {
/// `facade::impl-Packet::first_send_time`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn first_send_time(self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f4_first_send_time(self.0) }
}
}

impl Packet {
/// `facade::impl-Packet::lost`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn lost(self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f5_lost(self.0) }
}
}

impl Packet {
/// `facade::impl-Packet::tx_in_flight`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn tx_in_flight(self) -> u32 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f6_tx_in_flight(self.0) }
}
}

impl Packet {
/// `facade::impl-Packet::is_app_limited`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_app_limited(self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f7_is_app_limited(self.0) }
}
}

impl Delivery {
/// `facade::impl-Delivery::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Delivery {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Delivery(core::cell::UnsafeCell::new(mir::f8_new()), core::marker::PhantomData) }
}
}

impl Delivery {
/// `facade::impl-Delivery::duplicate`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn duplicate(&self) -> Delivery {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Delivery(core::cell::UnsafeCell::new(mir::f9_duplicate(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Delivery {
/// `facade::impl-Delivery::on_sent`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_sent(&mut self, a0: u64, a1: u16, a2: u64) -> Packet {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Packet(mir::f10_on_sent(core::ptr::from_mut(self).cast::<u8>(), a0, a1, a2), core::marker::PhantomData) }
}
}

impl Delivery {
/// `facade::impl-Delivery::on_acked`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_acked(&mut self, a0: u64, a1: u64, a2: u16) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f11_on_acked(core::ptr::from_mut(self).cast::<u8>(), a0, a1, a2) }
}
}

impl Delivery {
/// `facade::impl-Delivery::on_lost`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_lost(&mut self, a0: u16) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f12_on_lost(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Delivery {
/// `facade::impl-Delivery::mark_app_limited`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn mark_app_limited(&mut self, a0: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f13_mark_app_limited(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Delivery {
/// `facade::impl-Delivery::delivered`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn delivered(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f14_delivered(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Delivery {
/// `facade::impl-Delivery::delivered_time`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn delivered_time(&self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T11_Option = mir::f15_delivered_time(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Delivery {
/// `facade::impl-Delivery::first_send_time`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn first_send_time(&self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T11_Option = mir::f16_first_send_time(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Delivery {
/// `facade::impl-Delivery::lost`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn lost(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f17_lost(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Delivery {
/// `facade::impl-Delivery::is_app_limited`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn is_app_limited(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f18_is_app_limited(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Losses {
/// `facade::impl-Losses::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new() -> Losses {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Losses(core::cell::UnsafeCell::new(mir::f19_new()), core::marker::PhantomData) }
}
}

impl Losses {
/// `facade::impl-Losses::push`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn push(&mut self, a0: u64, a1: u16, a2: Packet) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f20_push(core::ptr::from_mut(self).cast::<u8>(), a0, a1, a2.0) }
}
}

impl Metrics {
/// `facade::impl-Metrics::ssthresh`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn ssthresh(self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T11_Option = mir::f21_ssthresh(self.0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Metrics {
/// `facade::impl-Metrics::pacing_rate`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn pacing_rate(self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T11_Option = mir::f22_pacing_rate(self.0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Metrics {
/// `facade::impl-Metrics::bandwidth_estimate`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn bandwidth_estimate(self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T11_Option = mir::f23_bandwidth_estimate(self.0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Metrics {
/// `facade::impl-Metrics::probe_inflight`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn probe_inflight(self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T11_Option = mir::f24_probe_inflight(self.0); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Path {
/// `facade::impl-Path::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: u16, a2: Time, a3: u64) -> Path {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Path(mir::f25_new(a0, a1, a2.0, a3), core::marker::PhantomData) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: bool, a2: bool, a3: Path) -> Bbr3 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Bbr3(core::cell::UnsafeCell::new(mir::f26_new(a0, a1, a2, a3.0)), core::marker::PhantomData) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::duplicate`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn duplicate(&self) -> Bbr3 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Bbr3(core::cell::UnsafeCell::new(mir::f27_duplicate(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::on_sent`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_sent(&mut self, a0: u64, a1: u16, a2: u64, a3: bool) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f28_on_sent(core::ptr::from_mut(self).cast::<u8>(), a0, a1, a2, a3) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::on_acked`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_acked(&mut self, a0: u64, a1: u16, a2: Packet, a3: Option<Time>) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f29_on_acked(core::ptr::from_mut(self).cast::<u8>(), a0, a1, a2.0, match a3 { None => T65_Option::v0(), Some(it) => T65_Option::v1(it.0) }) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::on_ack`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_ack(&mut self, a0: u64, a1: u64, a2: bool, a3: &mut Delivery) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f30_on_ack(core::ptr::from_mut(self).cast::<u8>(), a0, a1, a2, core::ptr::from_mut(a3).cast::<u8>()) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::on_loss`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_loss(&mut self, a0: u64, a1: &Losses, a2: u64, a3: bool, a4: &Delivery) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f31_on_loss(core::ptr::from_mut(self).cast::<u8>(), a0, core::ptr::from_ref(a1).cast_mut().cast::<u8>(), a2, a3, core::ptr::from_ref(a4).cast_mut().cast::<u8>()) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::on_ce`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_ce(&mut self, a0: u64, a1: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f32_on_ce(core::ptr::from_mut(self).cast::<u8>(), a0, a1) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::on_spurious_loss`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_spurious_loss(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f33_on_spurious_loss(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::on_cwnd_limited`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_cwnd_limited(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f34_on_cwnd_limited(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::on_app_limited`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_app_limited(&mut self, a0: u64, a1: &mut Delivery) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f35_on_app_limited(core::ptr::from_mut(self).cast::<u8>(), a0, core::ptr::from_mut(a1).cast::<u8>()) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::on_probe_filled`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_probe_filled(&mut self, a0: u64, a1: &mut Delivery) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f36_on_probe_filled(core::ptr::from_mut(self).cast::<u8>(), a0, core::ptr::from_mut(a1).cast::<u8>()) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::on_mtu_update`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_mtu_update(&mut self, a0: u16) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f37_on_mtu_update(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::on_ack_frequency_update`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_ack_frequency_update(&mut self, a0: u64, a1: Time) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f38_on_ack_frequency_update(core::ptr::from_mut(self).cast::<u8>(), a0, a1.0) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::needs_dense_acks`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn needs_dense_acks(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f39_needs_dense_acks(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::window`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn window(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f40_window(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::pace`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn pace(&mut self, a0: u64, a1: u64) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T11_Option = mir::f41_pace(core::ptr::from_mut(self).cast::<u8>(), a0, a1); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::burst`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn burst(&self) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T11_Option = mir::f42_burst(core::ptr::from_ref(self).cast_mut().cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Bbr3 {
/// `facade::impl-Bbr3::metrics`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn metrics(&self) -> Metrics {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Metrics(mir::f43_metrics(core::ptr::from_ref(self).cast_mut().cast::<u8>()), core::marker::PhantomData) }
}
}

impl Cubic {
/// `facade::impl-Cubic::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: Path) -> Cubic {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Cubic(core::cell::UnsafeCell::new(mir::f44_new(a0, a1.0)), core::marker::PhantomData) }
}
}

impl Cubic {
/// `facade::impl-Cubic::duplicate`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn duplicate(&self) -> Cubic {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Cubic(core::cell::UnsafeCell::new(mir::f45_duplicate(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Cubic {
/// `facade::impl-Cubic::on_sent`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_sent(&mut self, a0: u64, a1: u16, a2: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f46_on_sent(core::ptr::from_mut(self).cast::<u8>(), a0, a1, a2) }
}
}

impl Cubic {
/// `facade::impl-Cubic::on_ack`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_ack(&mut self, a0: Time) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f47_on_ack(core::ptr::from_mut(self).cast::<u8>(), a0.0) }
}
}

impl Cubic {
/// `facade::impl-Cubic::on_acked`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_acked(&mut self, a0: u64, a1: u64, a2: u16, a3: bool) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f48_on_acked(core::ptr::from_mut(self).cast::<u8>(), a0, a1, a2, a3) }
}
}

impl Cubic {
/// `facade::impl-Cubic::on_loss`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_loss(&mut self, a0: u64, a1: &Losses, a2: bool) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f49_on_loss(core::ptr::from_mut(self).cast::<u8>(), a0, core::ptr::from_ref(a1).cast_mut().cast::<u8>(), a2) }
}
}

impl Cubic {
/// `facade::impl-Cubic::on_ce`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_ce(&mut self, a0: u64, a1: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f50_on_ce(core::ptr::from_mut(self).cast::<u8>(), a0, a1) }
}
}

impl Cubic {
/// `facade::impl-Cubic::on_spurious_loss`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_spurious_loss(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f51_on_spurious_loss(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Cubic {
/// `facade::impl-Cubic::on_mtu_update`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn on_mtu_update(&mut self, a0: u16) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f52_on_mtu_update(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Cubic {
/// `facade::impl-Cubic::needs_dense_acks`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn needs_dense_acks(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f53_needs_dense_acks(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Cubic {
/// `facade::impl-Cubic::window`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn window(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f54_window(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Cubic {
/// `facade::impl-Cubic::pace`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn pace(&mut self, a0: u64, a1: u64) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T11_Option = mir::f55_pace(core::ptr::from_mut(self).cast::<u8>(), a0, a1); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

impl Cubic {
/// `facade::impl-Cubic::metrics`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn metrics(&self) -> Metrics {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Metrics(mir::f56_metrics(core::ptr::from_ref(self).cast_mut().cast::<u8>()), core::marker::PhantomData) }
}
}

impl Pacer {
/// `facade::impl-Pacer::new`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn new(a0: u64, a1: Time, a2: u64) -> Pacer {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Pacer(core::cell::UnsafeCell::new(mir::f57_new(a0, a1.0, a2)), core::marker::PhantomData) }
}
}

impl Pacer {
/// `facade::impl-Pacer::duplicate`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn duplicate(&self) -> Pacer {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Pacer(core::cell::UnsafeCell::new(mir::f58_duplicate(core::ptr::from_ref(self).cast_mut().cast::<u8>())), core::marker::PhantomData) }
}
}

impl Pacer {
/// `facade::impl-Pacer::set`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn set(&mut self, a0: u64, a1: Time, a2: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f59_set(core::ptr::from_mut(self).cast::<u8>(), a0, a1.0, a2) }
}
}

impl Pacer {
/// `facade::impl-Pacer::available`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn available(&mut self, a0: u64) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f60_available(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Pacer {
/// `facade::impl-Pacer::capacity`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn capacity(&self) -> u64 {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f61_capacity(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Pacer {
/// `facade::impl-Pacer::preempt`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn preempt(&mut self, a0: u64) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f62_preempt(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Pacer {
/// `facade::impl-Pacer::cancel_wait`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn cancel_wait(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f63_cancel_wait(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Pacer {
/// `facade::impl-Pacer::take`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn take(&mut self, a0: u64, a1: u64) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f64_take(core::ptr::from_mut(self).cast::<u8>(), a0, a1) }
}
}

impl Pacer {
/// `facade::impl-Pacer::ready_at`. Rattle proved that its MIR has no undefined behavior, whatever the arguments.
#[inline]
pub fn ready_at(&mut self, a0: u64, a1: u64) -> Option<u64> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T11_Option = mir::f65_ready_at(core::ptr::from_mut(self).cast::<u8>(), a0, a1); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, 8)) } } }
}
}

/// `facade::Time`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Time(mir::T0_Time, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Time {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Time {}

/// `facade::Packet`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Packet(mir::T2_Packet, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Packet {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Packet {}

/// `facade::Delivery`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Delivery(core::cell::UnsafeCell<mir::T8_Delivery>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Delivery {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f66_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Delivery {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Delivery {}

/// `facade::Losses`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Losses(core::cell::UnsafeCell<mir::T12_Losses>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Losses {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f67_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Losses {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Losses {}

/// `facade::Metrics`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Metrics(mir::T16_Metrics, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Metrics {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Metrics {}

/// `facade::Path`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Path(mir::T17_Path, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Path {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Path {}

/// `facade::Bbr3`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Bbr3(core::cell::UnsafeCell<mir::T19_Bbr3>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Bbr3 {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f68_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Bbr3 {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Bbr3 {}

/// `facade::Cubic`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Cubic(core::cell::UnsafeCell<mir::T66_Cubic>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Cubic {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f69_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Cubic {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Cubic {}

/// `facade::Pacer`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Pacer(core::cell::UnsafeCell<mir::T72_Pacer>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Pacer {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f70_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Pacer {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Pacer {}
