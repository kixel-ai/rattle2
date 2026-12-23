//! Runs moq's own controllers and the translation side by side, and panics at the first answer that differs.

use crate::Metrics;

type Reported = (
    u64,
    Option<u64>,
    Option<u64>,
    Option<u64>,
    Option<u64>,
    Option<u64>,
    bool,
);

/// All that a controller answers without changing.
pub(crate) fn reported(it: Metrics, burst: Option<u64>, dense: bool) -> Reported {
    (
        it.congestion_window,
        it.ssthresh,
        it.pacing_rate,
        it.bandwidth_estimate,
        it.probe_inflight,
        burst,
        dense,
    )
}

/// All of moq's state as it was after the last call. Some of its unit tests then write its private fields or call its
/// private functions, which the translation can't follow, so from there on the two aren't compared.
#[derive(Clone, Default)]
pub(crate) struct Seen(String);

impl std::fmt::Debug for Seen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Seen")
    }
}

impl Seen {
    pub fn update(&mut self, state: impl FnOnce() -> String) {
        if cfg!(test) {
            self.0 = state();
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn is_other(&self, state: impl FnOnce() -> String) -> bool {
        cfg!(test) && !self.0.is_empty() && self.0 != state()
    }
}

/// `Controller` for a type that implements `Original`, moq's own copy of that trait, and has `translated` and `seen`.
macro_rules! lockstep {
    ($name:ident) => {
        impl $name {
            fn is_changed(&self) -> bool {
                self.seen.is_other(|| format!("{self:?}"))
            }

            /// Stops comparing if a test changed moq's state since the last call.
            fn start(&mut self) {
                if self.translated.is_some() && self.is_changed() {
                    println!("lockstep: detached");
                    self.translated = None;
                }
            }

            fn end(&mut self) {
                if self.translated.is_some() {
                    let mut seen = std::mem::take(&mut self.seen);
                    seen.update(|| format!("{self:?}"));
                    self.seen = seen;
                    self.same();
                }
            }

            #[track_caller]
            fn same(&self) {
                use crate::{Controller, Original, lockstep::reported};
                if let Some(it) = &self.translated
                    && !self.is_changed()
                {
                    assert_eq!(
                        reported(
                            Original::metrics(self),
                            Original::burst(self),
                            Original::needs_dense_acks(self)
                        ),
                        reported(it.metrics(), it.burst(), it.needs_dense_acks()),
                        "lockstep: moq's and then the translation's"
                    );
                }
            }

            /// Gives both the counters as they were, since each may mark them.
            fn both(
                &mut self,
                delivery: &mut crate::Delivery,
                original: impl FnOnce(&mut Self, &mut crate::Delivery),
                translated: impl FnOnce(&mut crate::translated::$name, &mut crate::Delivery),
            ) {
                self.start();
                if self.translated.is_some() && delivery.is_changed() {
                    println!("lockstep: detached");
                    self.translated = None;
                }
                let before = delivery.translated.clone();
                original(self, delivery);
                if let Some(it) = &mut self.translated {
                    delivery.translated = before;
                    translated(it, delivery);
                }
                delivery.end();
                self.end();
            }

            fn each(
                &mut self,
                original: impl FnOnce(&mut Self),
                translated: impl FnOnce(&mut crate::translated::$name),
            ) {
                self.start();
                original(self);
                if let Some(it) = &mut self.translated {
                    translated(it);
                }
                self.end();
            }
        }

        impl crate::Controller for $name {
            fn on_sent(&mut self, sent: crate::Sent, packet: &mut crate::Packet) {
                let mut copy = *packet;
                self.each(
                    |it| crate::Original::on_sent(it, sent, packet),
                    |it| it.on_sent(sent, &mut copy),
                );
            }

            fn on_cwnd_limited(&mut self) {
                self.each(crate::Original::on_cwnd_limited, |it| it.on_cwnd_limited());
            }

            fn on_app_limited(&mut self, in_flight: u64, delivery: &mut crate::Delivery) {
                self.both(
                    delivery,
                    |it, delivery| crate::Original::on_app_limited(it, in_flight, delivery),
                    |it, delivery| it.on_app_limited(in_flight, delivery),
                );
            }

            fn on_probe_filled(&mut self, in_flight: u64, delivery: &mut crate::Delivery) {
                self.both(
                    delivery,
                    |it, delivery| crate::Original::on_probe_filled(it, in_flight, delivery),
                    |it, delivery| it.on_probe_filled(in_flight, delivery),
                );
            }

            fn on_ack(&mut self, ack: crate::Ack<'_>, delivery: &mut crate::Delivery) {
                self.both(
                    delivery,
                    |it, delivery| crate::Original::on_ack(it, ack, delivery),
                    |it, delivery| it.on_ack(ack, delivery),
                );
            }

            fn on_loss(&mut self, loss: crate::Loss<'_>, delivery: &crate::Delivery) {
                if self.translated.is_some() && delivery.is_changed() {
                    println!("lockstep: detached");
                    self.translated = None;
                }
                self.each(
                    |it| crate::Original::on_loss(it, loss, delivery),
                    |it| it.on_loss(loss, delivery),
                );
            }

            fn on_ce(&mut self, ce: crate::Ce) {
                self.each(|it| crate::Original::on_ce(it, ce), |it| it.on_ce(ce));
            }

            fn on_spurious_loss(&mut self) {
                self.each(crate::Original::on_spurious_loss, |it| {
                    it.on_spurious_loss()
                });
            }

            fn on_mtu_update(&mut self, mtu: u16) {
                self.each(
                    |it| crate::Original::on_mtu_update(it, mtu),
                    |it| it.on_mtu_update(mtu),
                );
            }

            fn on_ack_frequency_update(&mut self, threshold: u64, delay: std::time::Duration) {
                self.each(
                    |it| crate::Original::on_ack_frequency_update(it, threshold, delay),
                    |it| it.on_ack_frequency_update(threshold, delay),
                );
            }

            fn needs_dense_acks(&self) -> bool {
                self.same();
                crate::Original::needs_dense_acks(self)
            }

            fn window(&self) -> u64 {
                crate::Original::window(self)
            }

            fn pace(&mut self, now: crate::Instant, bytes: u64) -> Option<crate::Instant> {
                self.start();
                let original = crate::Original::pace(self, now, bytes);
                if let Some(it) = &mut self.translated {
                    assert_eq!(original, it.pace(now, bytes), "lockstep: when to send");
                }
                self.end();
                original
            }

            fn burst(&self) -> Option<u64> {
                self.same();
                crate::Original::burst(self)
            }

            fn metrics(&self) -> crate::Metrics {
                self.same();
                crate::Original::metrics(self)
            }

            fn probes(&self) -> bool {
                let original = crate::Original::probes(self);
                if let Some(it) = &self.translated {
                    assert_eq!(original, it.probes(), "lockstep: whether it probes");
                }
                original
            }

            fn clone_box(&self) -> Box<dyn crate::Controller> {
                crate::Original::clone_box(self)
            }
        }
    };
}
pub(crate) use lockstep;
