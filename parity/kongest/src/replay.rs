//! Runs calls on the real `kongest`, as `rattle/parity` runs them on the port.

use std::sync::Arc;
use std::time::Duration;

use kongest::{
    Ack, Acked, Ce, Controller, Delivery, Factory, Init, Instant, Loss, Lost, Pacer, Packet, Sent,
    Unlimited, bbr3, cubic,
};

struct InFlight {
    sent: Instant,
    bytes: u16,
    packet: Packet,
}

pub struct Replay {
    pub controller: Box<dyn Controller>,
    delivery: Delivery,
    packets: Vec<InFlight>,
    pacer: Pacer,
}

fn number(word: &str) -> u64 {
    word.parse().unwrap()
}

fn duration(word: &str) -> Duration {
    Duration::from_nanos(number(word))
}

fn instant(word: &str) -> Instant {
    Instant::ZERO.checked_add(duration(word)).unwrap()
}

pub fn nanos(at: Instant) -> u64 {
    at.duration_since(Instant::ZERO)
        .as_nanos()
        .try_into()
        .unwrap()
}

fn optional(value: Option<u64>) -> String {
    value.map_or("-".to_string(), |value| value.to_string())
}

fn flag(value: bool) -> String {
    u8::from(value).to_string()
}

fn build(name: &str, init: Init, window: u64) -> Box<dyn Controller> {
    let factory: Arc<dyn Factory> = match name {
        "bbr3" | "kbr" | "delay" => {
            let mut config = match name {
                "kbr" => bbr3::Config::kbr(),
                _ => bbr3::Config::default(),
            };
            config.delay_bound(name == "delay").initial_window(window);
            Arc::new(config)
        }
        "cubic" => {
            let mut config = cubic::Config::default();
            config.initial_window(window);
            Arc::new(config)
        }
        "unlimited" => Arc::new(Unlimited),
        other => panic!("no such controller: {other}"),
    };
    factory.build(init)
}

impl Replay {
    pub fn new() -> Self {
        Self {
            controller: build(
                "unlimited",
                Init::new(Instant::ZERO, 1200, Duration::ZERO),
                0,
            ),
            delivery: Delivery::default(),
            packets: Vec::new(),
            pacer: Pacer::new(0, Duration::ZERO, Instant::ZERO),
        }
    }

    pub fn call(&mut self, call: &str) -> String {
        let words: Vec<&str> = call.split(' ').collect();
        let answer = match words[0] {
            "pacer" => self.pacer(&words),
            _ => self.controller(&words),
        };
        answer.join(" ")
    }

    fn pacer(&mut self, words: &[&str]) -> Vec<String> {
        let mut answer = Vec::new();
        match words[1] {
            "new" => {
                self.pacer = Pacer::new(number(words[2]), duration(words[3]), instant(words[4]))
            }
            "set" => self
                .pacer
                .set(number(words[2]), duration(words[3]), instant(words[4])),
            "available" => answer.push(self.pacer.available(instant(words[2])).to_string()),
            "take" => answer.push(flag(self.pacer.take(number(words[2]), instant(words[3])))),
            "ready" => answer.push(optional(
                self.pacer
                    .ready_at(number(words[2]), instant(words[3]))
                    .map(nanos),
            )),
            "preempt" => self.pacer.preempt(instant(words[2])),
            "cancel" => self.pacer.cancel_wait(),
            other => panic!("no such call: {other}"),
        }
        answer.push(self.pacer.capacity().to_string());
        answer
    }

    fn controller(&mut self, words: &[&str]) -> Vec<String> {
        let mut answer = Vec::new();
        match words[0] {
            "new" => {
                let mut init = Init::new(
                    instant(words[5]),
                    words[2].parse().unwrap(),
                    duration(words[3]),
                );
                init.seed = number(words[4]);
                self.controller = build(words[1], init, number(words[6]));
                self.delivery = Delivery::default();
                self.packets.clear();
            }
            "sent" => {
                let sent = Sent::new(
                    instant(words[1]),
                    words[2].parse().unwrap(),
                    number(words[3]),
                );
                let mut packet = self.delivery.on_sent(sent);
                self.controller.on_sent(sent, &mut packet);
                self.packets.push(InFlight {
                    sent: sent.now,
                    bytes: sent.bytes,
                    packet,
                });
            }
            "ack" => {
                let packets: Vec<Acked> = words[5..]
                    .iter()
                    .map(|word| {
                        let (packet, received) = match word.split_once(':') {
                            Some((packet, received)) => (packet, Some(duration(received))),
                            None => (*word, None),
                        };
                        let of = &self.packets[number(packet) as usize];
                        let mut acked = Acked::new(of.sent, of.bytes, of.packet);
                        acked.received = received;
                        acked
                    })
                    .collect();
                let mut ack = Ack::new(
                    instant(words[1]),
                    &packets,
                    number(words[2]),
                    duration(words[4]),
                );
                ack.app_limited = words[3] == "1";
                self.delivery.on_ack(&ack);
                self.controller.on_ack(ack, &mut self.delivery);
            }
            "loss" => {
                let packets: Vec<Lost> = words[4..]
                    .iter()
                    .map(|word| {
                        let of = &self.packets[number(word) as usize];
                        Lost::new(of.sent, of.bytes, of.packet)
                    })
                    .collect();
                let mut loss = Loss::new(instant(words[1]), &packets, number(words[2]));
                loss.persistent = words[3] == "1";
                self.delivery.on_loss(&loss);
                self.controller.on_loss(loss, &self.delivery);
            }
            "ce" => {
                let sent = self.packets[number(words[2]) as usize].sent;
                self.controller.on_ce(Ce::new(instant(words[1]), sent));
            }
            "spurious" => self.controller.on_spurious_loss(),
            "mtu" => self.controller.on_mtu_update(words[1].parse().unwrap()),
            "blocked" => self.controller.on_cwnd_limited(),
            "drained" => self
                .controller
                .on_app_limited(number(words[1]), &mut self.delivery),
            "filled" => self
                .controller
                .on_probe_filled(number(words[1]), &mut self.delivery),
            "frequency" => self
                .controller
                .on_ack_frequency_update(number(words[1]), duration(words[2])),
            "clone" => self.controller = self.controller.clone_box(),
            "pace" => {
                let at = self.controller.pace(instant(words[1]), number(words[2]));
                answer.push(optional(at.map(nanos)));
            }
            other => panic!("no such call: {other}"),
        }
        let metrics = self.controller.metrics();
        answer.extend([
            self.controller.window().to_string(),
            optional(self.controller.burst()),
            flag(self.controller.needs_dense_acks()),
            flag(self.controller.probes()),
            metrics.congestion_window.to_string(),
            optional(metrics.ssthresh),
            optional(metrics.pacing_rate),
            optional(metrics.bandwidth_estimate),
            optional(metrics.probe_inflight),
            self.delivery.delivered().to_string(),
            self.delivery.lost().to_string(),
            flag(self.delivery.is_app_limited()),
            optional(self.delivery.delivered_time().map(nanos)),
            optional(self.delivery.first_send_time().map(nanos)),
        ]);
        answer
    }
}
