//! A congestion controller that a script steers, and a path's data with one.

use super::super::paths::PathData;
use super::resend::address;
use crate::congestion::{
    Ack, Ce, Controller, Delivery, Factory, Init, Loss, Metrics, Packet, Sent,
};
use crate::{Duration, Instant, duration_nanos, instant, nanos, transport};
use std::cell::RefCell;
use std::sync::Arc;

thread_local! {
    /// What `kuic` told its controllers, which it keeps to itself.
    static HEARD: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

/// Takes what controllers were built with, and heard of the frequency of ACKs, since the last call.
pub(super) fn heard() -> Vec<u64> {
    HEARD.take()
}

/// `kuic` can only look at what is in its box, so the script steers what is behind it.
#[derive(Copy, Clone)]
pub(super) struct Control {
    pub(super) window: u64,
    pub(super) dense: bool,
    pub(super) estimate: Option<u64>,
    pub(super) probe: Option<u64>,
}

impl Control {
    pub(super) fn new(window: u64) -> Self {
        Self {
            window,
            dense: false,
            estimate: None,
            probe: None,
        }
    }
}

impl Factory for Control {
    fn build(self: Arc<Self>, init: Init) -> Box<dyn Controller> {
        HEARD.with_borrow_mut(|it| {
            it.extend([
                nanos(init.now),
                init.mtu.into(),
                duration_nanos(init.rtt),
                init.seed,
            ]);
        });
        Box::new(*self)
    }
}

impl Controller for Control {
    fn on_sent(&mut self, _: Sent, _: &mut Packet) {}
    fn on_ack(&mut self, _: Ack<'_>, _: &mut Delivery) {}
    fn on_loss(&mut self, _: Loss<'_>, _: &Delivery) {}
    fn on_ce(&mut self, _: Ce) {}
    fn on_mtu_update(&mut self, _: u16) {}

    fn on_ack_frequency_update(&mut self, threshold: u64, delay: Duration) {
        HEARD.with_borrow_mut(|it| it.extend([threshold, duration_nanos(delay)]));
    }

    fn needs_dense_acks(&self) -> bool {
        self.dense
    }

    fn window(&self) -> u64 {
        self.window
    }

    fn pace(&mut self, _: Instant, _: u64) -> Option<Instant> {
        None
    }

    fn metrics(&self) -> Metrics {
        let mut it = Metrics::new(self.window);
        it.bandwidth_estimate = self.estimate;
        it.probe_inflight = self.probe;
        it
    }

    fn clone_box(&self) -> Box<dyn Controller> {
        Box::new(*self)
    }
}

pub(super) fn config(control: Control) -> transport::Config {
    transport::Config {
        congestion: Arc::new(control),
        ..Default::default()
    }
}

/// A path to one address, which never looks for a larger MTU.
pub(super) fn data(config: &transport::Config, now: u64) -> PathData {
    PathData::new(address(0, 443), false, None, 0, instant(now), 0, config)
}
