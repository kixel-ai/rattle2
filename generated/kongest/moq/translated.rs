//! Puts the translation behind this crate's own traits and types, so what uses `kongest` stays as it is.
//! `moq.sh` copies this into `rs/kongest/src`, beside what `mir2rs` wrote.

use std::fmt;
use std::time::Duration;

use crate::api;
use crate::{Ack, Ce, Controller, Init, Instant, Loss, Metrics, Packet, Sent};

fn time(it: Duration) -> api::Time {
    api::Time::new(it.as_secs(), it.subsec_nanos())
}

fn at(nanos: Option<u64>) -> Option<Instant> {
    nanos.map(Instant::from_nanos)
}

fn path(init: Init) -> api::Path {
    api::Path::new(init.now.to_nanos(), init.mtu, time(init.rtt), init.seed)
}

/// A stamp as the translation has it. No translated controller reads the probe cluster.
fn stamp(it: &Packet) -> api::Packet {
    api::Packet::new(
        it.delivered,
        it.delivered_time.to_nanos(),
        it.first_send_time.to_nanos(),
        it.lost,
        it.tx_in_flight,
        it.is_app_limited,
    )
}

fn losses(loss: &Loss<'_>) -> api::Losses {
    let mut losses = api::Losses::new();
    for it in loss.packets {
        losses.push(it.sent.to_nanos(), it.bytes, stamp(&it.packet));
    }
    losses
}

fn metrics(congestion_window: u64, it: api::Metrics) -> Metrics {
    Metrics {
        congestion_window,
        ssthresh: it.ssthresh(),
        pacing_rate: it.pacing_rate(),
        bandwidth_estimate: it.bandwidth_estimate(),
        probe_inflight: it.probe_inflight(),
    }
}

/// One path's delivery counters, equivalent to the draft's `C` rate-sampling fields.
///
/// The transport keeps one beside each path's controller, built, cloned, and dropped with it, and
/// drives it once per send, ACK, and loss before telling the controller.
pub struct Delivery(api::Delivery);

impl Default for Delivery {
    fn default() -> Self {
        Self(api::Delivery::new())
    }
}

impl Clone for Delivery {
    fn clone(&self) -> Self {
        Self(self.0.duplicate())
    }
}

impl fmt::Debug for Delivery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Delivery")
            .field("delivered", &self.delivered())
            .field("lost", &self.lost())
            .finish_non_exhaustive()
    }
}

impl Delivery {
    pub(crate) fn translated(&self) -> &api::Delivery {
        &self.0
    }

    pub(crate) fn translated_mut(&mut self) -> &mut api::Delivery {
        &mut self.0
    }

    /// Stamps a packet counted in flight with the counters.
    pub fn on_sent(&mut self, sent: Sent) -> Packet {
        let it = self
            .0
            .on_sent(sent.now.to_nanos(), sent.bytes, sent.in_flight);
        Packet {
            delivered: it.delivered(),
            delivered_time: Instant::from_nanos(it.delivered_time()),
            first_send_time: Instant::from_nanos(it.first_send_time()),
            lost: it.lost(),
            tx_in_flight: it.tx_in_flight(),
            is_app_limited: it.is_app_limited(),
            #[cfg(feature = "lab")]
            probe_cluster: None,
        }
    }

    /// Counts an ACK's packets delivered, and ends an application-limited phase they passed.
    pub fn on_ack(&mut self, ack: &Ack<'_>) {
        for it in ack.packets {
            self.0
                .on_acked(ack.now.to_nanos(), it.sent.to_nanos(), it.bytes);
        }
    }

    /// Counts a loss's packets lost.
    pub fn on_loss(&mut self, loss: &Loss<'_>) {
        for it in loss.packets {
            self.0.on_lost(it.bytes);
        }
    }

    /// Packets sent until `in_flight` more bytes are delivered are application-limited.
    pub fn mark_app_limited(&mut self, in_flight: u64) {
        self.0.mark_app_limited(in_flight);
    }

    /// Bytes delivered on this path.
    pub fn delivered(&self) -> u64 {
        self.0.delivered()
    }

    /// The start of the interval the next stamp measures from.
    pub fn delivered_time(&self) -> Option<Instant> {
        at(self.0.delivered_time())
    }

    /// The send time of the packet most recently acknowledged, or of the most recent send after
    /// an idle period.
    pub fn first_send_time(&self) -> Option<Instant> {
        at(self.0.first_send_time())
    }

    /// Bytes declared lost on this path.
    pub fn lost(&self) -> u64 {
        self.0.lost()
    }

    /// Whether the path is in an application-limited phase.
    pub fn is_app_limited(&self) -> bool {
        self.0.is_app_limited()
    }
}

pub(crate) struct Bbr3(api::Bbr3);

impl Bbr3 {
    pub fn new(initial_window: u64, is_kbr: bool, delay_bound: bool, init: Init) -> Self {
        Self(api::Bbr3::new(
            initial_window,
            is_kbr,
            delay_bound,
            path(init),
        ))
    }
}

impl Clone for Bbr3 {
    fn clone(&self) -> Self {
        Self(self.0.duplicate())
    }
}

impl fmt::Debug for Bbr3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bbr3").finish_non_exhaustive()
    }
}

impl Controller for Bbr3 {
    fn on_sent(&mut self, sent: Sent, packet: &mut Packet) {
        self.0.on_sent(
            sent.now.to_nanos(),
            sent.bytes,
            sent.in_flight,
            packet.is_app_limited,
        );
    }

    fn on_cwnd_limited(&mut self) {
        self.0.on_cwnd_limited();
    }

    fn on_app_limited(&mut self, in_flight: u64, delivery: &mut crate::Delivery) {
        self.0.on_app_limited(in_flight, delivery.translated_mut());
    }

    fn on_probe_filled(&mut self, in_flight: u64, delivery: &mut crate::Delivery) {
        self.0.on_probe_filled(in_flight, delivery.translated_mut());
    }

    fn on_ack(&mut self, ack: Ack<'_>, delivery: &mut crate::Delivery) {
        for it in ack.packets {
            self.0.on_acked(
                it.sent.to_nanos(),
                it.bytes,
                stamp(&it.packet),
                it.received.map(time),
            );
        }
        self.0.on_ack(
            ack.now.to_nanos(),
            ack.in_flight,
            ack.app_limited,
            delivery.translated_mut(),
        );
    }

    fn on_loss(&mut self, loss: Loss<'_>, delivery: &crate::Delivery) {
        self.0.on_loss(
            loss.now.to_nanos(),
            &losses(&loss),
            loss.in_flight,
            loss.persistent,
            delivery.translated(),
        );
    }

    fn on_ce(&mut self, ce: Ce) {
        self.0.on_ce(ce.now.to_nanos(), ce.sent.to_nanos());
    }

    fn on_spurious_loss(&mut self) {
        self.0.on_spurious_loss();
    }

    fn on_mtu_update(&mut self, new_mtu: u16) {
        self.0.on_mtu_update(new_mtu);
    }

    fn on_ack_frequency_update(&mut self, threshold: u64, requested_max_ack_delay: Duration) {
        self.0
            .on_ack_frequency_update(threshold, time(requested_max_ack_delay));
    }

    fn needs_dense_acks(&self) -> bool {
        self.0.needs_dense_acks()
    }

    fn window(&self) -> u64 {
        self.0.window()
    }

    fn pace(&mut self, now: Instant, bytes: u64) -> Option<Instant> {
        at(self.0.pace(now.to_nanos(), bytes))
    }

    fn burst(&self) -> Option<u64> {
        self.0.burst()
    }

    fn metrics(&self) -> Metrics {
        metrics(self.window(), self.0.metrics())
    }

    fn probes(&self) -> bool {
        true
    }

    fn clone_box(&self) -> Box<dyn Controller> {
        Box::new(self.clone())
    }
}

pub(crate) struct Cubic(api::Cubic);

impl Cubic {
    pub fn new(initial_window: u64, init: Init) -> Self {
        Self(api::Cubic::new(initial_window, path(init)))
    }
}

impl Clone for Cubic {
    fn clone(&self) -> Self {
        Self(self.0.duplicate())
    }
}

impl fmt::Debug for Cubic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cubic").finish_non_exhaustive()
    }
}

impl Controller for Cubic {
    fn on_sent(&mut self, sent: Sent, _packet: &mut Packet) {
        self.0
            .on_sent(sent.now.to_nanos(), sent.bytes, sent.in_flight);
    }

    fn on_ack(&mut self, ack: Ack<'_>, _delivery: &mut crate::Delivery) {
        self.0.on_ack(time(ack.rtt));
        for it in ack.packets {
            self.0.on_acked(
                ack.now.to_nanos(),
                it.sent.to_nanos(),
                it.bytes,
                ack.app_limited,
            );
        }
    }

    fn on_loss(&mut self, loss: Loss<'_>, _delivery: &crate::Delivery) {
        self.0
            .on_loss(loss.now.to_nanos(), &losses(&loss), loss.persistent);
    }

    fn on_ce(&mut self, ce: Ce) {
        self.0.on_ce(ce.now.to_nanos(), ce.sent.to_nanos());
    }

    fn on_spurious_loss(&mut self) {
        self.0.on_spurious_loss();
    }

    fn on_mtu_update(&mut self, new_mtu: u16) {
        self.0.on_mtu_update(new_mtu);
    }

    fn needs_dense_acks(&self) -> bool {
        self.0.needs_dense_acks()
    }

    fn window(&self) -> u64 {
        self.0.window()
    }

    fn pace(&mut self, now: Instant, bytes: u64) -> Option<Instant> {
        at(self.0.pace(now.to_nanos(), bytes))
    }

    fn metrics(&self) -> Metrics {
        metrics(self.window(), self.0.metrics())
    }

    fn clone_box(&self) -> Box<dyn Controller> {
        Box::new(self.clone())
    }
}

/// A token bucket for packet payloads, initially full and refilled at a fixed bit rate.
///
/// Use [`take`](Self::take) for traffic that can be dropped and [`ready_at`](Self::ready_at)
/// to wait for a packet that must be delivered. Both draw from the same burst.
pub struct Pacer(api::Pacer);

impl Clone for Pacer {
    fn clone(&self) -> Self {
        Self(self.0.duplicate())
    }
}

impl fmt::Debug for Pacer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pacer")
            .field("capacity", &self.capacity())
            .finish_non_exhaustive()
    }
}

impl Pacer {
    /// Start with `burst` worth of whole bytes at `bits_per_second`.
    pub fn new(bits_per_second: u64, burst: Duration, now: Instant) -> Self {
        Self(api::Pacer::new(
            bits_per_second,
            time(burst),
            now.to_nanos(),
        ))
    }

    /// Change the rate and burst, retaining earned credit up to the new burst.
    pub fn set(&mut self, bits_per_second: u64, burst: Duration, now: Instant) {
        self.0.set(bits_per_second, time(burst), now.to_nanos());
    }

    /// Whole bytes available now, capped at the configured burst.
    pub fn available(&mut self, now: Instant) -> u64 {
        self.0.available(now.to_nanos())
    }

    /// Maximum credit that can accumulate while idle, in bytes.
    pub fn capacity(&self) -> u64 {
        self.0.capacity()
    }

    /// Temporarily give another packet priority without spending the queued packet's excess.
    pub fn preempt(&mut self, now: Instant) {
        self.0.preempt(now.to_nanos());
    }

    /// Discard the current wait and resume any suspended reservation.
    pub fn cancel_wait(&mut self) {
        self.0.cancel_wait();
    }

    /// Spend a packet's payload if there is enough credit, leaving it untouched otherwise.
    pub fn take(&mut self, bytes: u64, now: Instant) -> bool {
        self.0.take(bytes, now.to_nanos())
    }

    /// Earliest send time for the head packet, or `None` when paused or beyond clock range.
    pub fn ready_at(&mut self, bytes: u64, now: Instant) -> Option<Instant> {
        at(self.0.ready_at(bytes, now.to_nanos()))
    }
}
