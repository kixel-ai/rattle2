//! moq has no benchmark that runs a real congestion controller. Each of these is one, with its delivery counters, on a
//! simulated bottleneck that acknowledges `batch` packets at a time and drops what doesn't fit its queue.
//! `moq.sh count` adds this file to kuic.

use std::collections::VecDeque;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use kongest::{
    Ack, Acked, Controller, Delivery, Factory, Init, Instant, Loss, Lost, Packet, Sent, bbr3, cubic,
};
use swole::bench;

const PACKETS: u64 = 10_000;
const SIZE: u16 = 1200;

#[derive(Clone, Copy)]
struct Case {
    controller: &'static str,
    batch: usize,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}/acks_{}", self.controller, self.batch)
    }
}

fn cases() -> Vec<Case> {
    ["kbr", "bbr", "cubic"]
        .into_iter()
        .flat_map(|controller| [1, 2, 10, 64].map(|batch| Case { controller, batch }))
        .collect()
}

struct Flight {
    sent: Instant,
    arrives: Instant,
    is_lost: bool,
    packet: Packet,
}

struct Path {
    case: Case,
    controller: Box<dyn Controller>,
    delivery: Delivery,
    now: Instant,
    /// When the bottleneck is done with what it has.
    free: Instant,
    flights: VecDeque<Flight>,
    acked: Vec<Acked>,
    lost: Vec<Lost>,
    has_lost: bool,
}

const RTT: Duration = Duration::from_millis(20);
/// 100 Mbit/s.
const PER_PACKET: Duration = Duration::from_micros(96);
/// Half of what the path holds.
const QUEUE: Duration = Duration::from_millis(10);

fn path(case: Case) -> Path {
    let now = Instant::now();
    let factory: Arc<dyn Factory> = match case.controller {
        "kbr" => Arc::new(bbr3::Config::kbr()),
        "bbr" => Arc::new(bbr3::Config::default()),
        _ => Arc::new(cubic::Config::default()),
    };
    Path {
        case,
        controller: factory.build(Init::new(now, SIZE, RTT)),
        delivery: Delivery::default(),
        now,
        free: now,
        flights: VecDeque::with_capacity(4096),
        acked: Vec::with_capacity(64),
        lost: Vec::with_capacity(4096),
        has_lost: false,
    }
}

impl Path {
    fn in_flight(&self) -> u64 {
        self.flights.len() as u64 * u64::from(SIZE)
    }

    /// Sends a packet unless the window is full, or says when the pacer allows it.
    fn send(&mut self) -> Result<(), Option<Instant>> {
        let in_flight = self.in_flight() + u64::from(SIZE);
        if in_flight > self.controller.window() {
            self.controller.on_cwnd_limited();
            return Err(None);
        }
        if let Some(at) = self.controller.pace(self.now, SIZE.into()) {
            return Err(Some(at));
        }
        let sent = Sent::new(self.now, SIZE, in_flight);
        let mut packet = self.delivery.on_sent(sent);
        self.controller.on_sent(sent, &mut packet);
        let start = self.free.max(self.now);
        let is_lost = start.saturating_duration_since(self.now) > QUEUE;
        if !is_lost {
            self.free = start.saturating_add(PER_PACKET);
        }
        self.flights.push_back(Flight {
            sent: self.now,
            arrives: self.free.saturating_add(RTT),
            is_lost,
            packet,
        });
        Ok(())
    }

    /// The next ACK, and what was lost before it.
    fn receive(&mut self) {
        self.acked.clear();
        self.lost.clear();
        while self.acked.len() < self.case.batch {
            let Some(flight) = self.flights.pop_front() else {
                break;
            };
            if flight.is_lost {
                self.lost.push(Lost::new(flight.sent, SIZE, flight.packet));
            } else {
                self.now = self.now.max(flight.arrives);
                self.acked
                    .push(Acked::new(flight.sent, SIZE, flight.packet));
            }
        }
        let in_flight = self.in_flight();
        if !self.lost.is_empty() {
            self.has_lost = true;
            let loss = Loss::new(self.now, &self.lost, in_flight);
            self.delivery.on_loss(&loss);
            self.controller.on_loss(loss, &self.delivery);
        }
        if let Some(newest) = self.acked.last() {
            let rtt = self.now.saturating_duration_since(newest.sent);
            let ack = Ack::new(self.now, &self.acked, in_flight, rtt);
            self.delivery.on_ack(&ack);
            self.controller.on_ack(ack, &mut self.delivery);
        }
    }

    /// When the last packet of the next ACK arrives.
    fn next_ack(&self) -> Option<Instant> {
        self.flights
            .iter()
            .filter(|it| !it.is_lost)
            .take(self.case.batch)
            .last()
            .map(|it| it.arrives)
    }
}

/// `PACKETS` packets of one connection that always has more to send, from its first.
#[bench(args = cases(), setup = path, items = |_: Case| PACKETS)]
fn bottleneck(path: &mut Path) {
    let mut count = 0;
    while count < PACKETS {
        match path.send() {
            Ok(()) => count += 1,
            Err(Some(at)) if path.next_ack().is_none_or(|ack| at <= ack) => path.now = at,
            Err(_) => path.receive(),
        }
    }
    assert!(path.has_lost);
}

fn main() {
    swole::main();
}
