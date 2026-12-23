//! Drives the real controllers over a simulated bottleneck, and records each call.
//!
//! What a controller allows decides what is sent next, so its calls come from a run of the real one.

use std::collections::VecDeque;

use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg32;

use crate::replay::Replay;

const MILLISECOND: u64 = 1_000_000;
const SECOND: u64 = 1000 * MILLISECOND;

/// A path, and how the application uses it.
struct Path {
    bytes_per_second: u64,
    /// The rate after half the run.
    later: u64,
    round_trip: u64,
    /// The most bytes that the bottleneck's queue holds.
    queue: u64,
    /// One packet in this many is lost at random, or none if 0.
    lossy: u32,
    /// Marks packets instead of dropping them once half the queue is full.
    marks: bool,
    /// Reports when packets arrived.
    timestamps: bool,
    /// The most packets that the application has to send in each tick, or no limit if 0.
    limited: u64,
    /// The most that a packet is late by.
    jitter: u64,
    /// Fills an application's gaps with probes.
    probes: bool,
    /// Sends a larger packet right behind some others, as a probe of the MTU can leave before the pacer allows it.
    larger: bool,
}

const LINK: Path = Path {
    bytes_per_second: 250_000,
    later: 250_000,
    round_trip: 40 * MILLISECOND,
    queue: 20_000,
    lossy: 0,
    marks: false,
    timestamps: false,
    limited: 0,
    jitter: 2 * MILLISECOND,
    probes: false,
    larger: false,
};

/// Every call of every run, in order.
pub fn calls() -> Vec<String> {
    let mut run = Run {
        calls: Vec::new(),
        replay: Replay::new(),
    };
    let paths = [
        LINK,
        Path {
            round_trip: 200 * MILLISECOND,
            queue: 100_000,
            lossy: 100,
            ..LINK
        },
        Path {
            later: 80_000,
            timestamps: true,
            queue: 60_000,
            ..LINK
        },
        Path {
            bytes_per_second: 80_000,
            later: 400_000,
            timestamps: true,
            marks: true,
            ..LINK
        },
        Path {
            limited: 1,
            probes: true,
            timestamps: true,
            lossy: 200,
            ..LINK
        },
        Path {
            round_trip: MILLISECOND / 2,
            bytes_per_second: 500_000,
            later: 100_000,
            queue: 6000,
            ..LINK
        },
        // So slow that the pacer's burst is one packet at any rate.
        Path {
            bytes_per_second: 80_000,
            later: 50_000,
            larger: true,
            ..LINK
        },
    ];
    for (index, path) in paths.iter().enumerate() {
        for controller in ["bbr3", "kbr", "delay", "cubic", "unlimited"] {
            for seed in 0..2 {
                run.path(controller, path, 2 * index as u64 + seed);
            }
        }
    }
    for seed in 0..40 {
        run.pacer(seed);
    }
    run.calls
}

struct Run {
    calls: Vec<String>,
    replay: Replay,
}

struct Flying {
    number: usize,
    sent: u64,
    bytes: u64,
    /// When it reaches the peer, or `None` if it is lost on the way.
    arrives: Option<u64>,
    marked: bool,
}

impl Run {
    fn call(&mut self, call: String) -> String {
        let answer = self.replay.call(&call);
        self.calls.push(call);
        answer
    }

    fn path(&mut self, controller: &str, path: &Path, seed: u64) {
        let mut random = Pcg32::seed_from_u64(seed);
        let start = 5 * SECOND;
        let end = start + 14 * SECOND;
        // Ticks of a quarter round trip, but no finer than a millisecond.
        let tick = (path.round_trip / 4).max(5 * MILLISECOND);
        let window = [12_000, 40_000][seed as usize % 2];
        let mut bytes = 1200;
        let mut round_trip = path.round_trip;
        let mut flying: VecDeque<Flying> = VecDeque::new();
        let mut in_flight = 0;
        let mut sent = 0;
        let mut free = start;
        let mut limited = false;
        // The peer's clock started 3 s after ours.
        let mut behind = 3 * SECOND;

        self.call(format!(
            "new {controller} {bytes} {} {seed} {start} {window}",
            100 * MILLISECOND
        ));
        let mut now = start;
        while now < end {
            let rate = if now < start + 7 * SECOND {
                path.bytes_per_second
            } else {
                path.later
            };

            // What arrived, and reached us again half a round trip later.
            let (acked, waiting): (Vec<Flying>, Vec<Flying>) =
                flying.drain(..).partition(|packet| {
                    packet
                        .arrives
                        .is_some_and(|at| at + path.round_trip / 2 <= now)
                });
            flying = waiting.into();
            if let Some(newest) = acked.iter().map(|packet| packet.number).max() {
                // Three packets after it, a missing one counts as lost, whether or not it is.
                let (lost, waiting): (Vec<Flying>, Vec<Flying>) = flying
                    .drain(..)
                    .partition(|packet| packet.number + 3 <= newest);
                flying = waiting.into();
                in_flight -= lost
                    .iter()
                    .chain(&acked)
                    .map(|packet| packet.bytes)
                    .sum::<u64>();
                let acked_bytes: u64 = acked.iter().map(|packet| packet.bytes).sum();
                if !lost.is_empty() {
                    let persistent = lost.len() > 5 && random.random_bool(0.5);
                    let numbers: Vec<String> = lost
                        .iter()
                        .map(|packet| packet.number.to_string())
                        .collect();
                    let numbers = numbers.join(" ");
                    self.call(format!(
                        "loss {now} {} {} {numbers}",
                        in_flight + acked_bytes,
                        u8::from(persistent)
                    ));
                }
                let latest = now - acked.iter().map(|packet| packet.sent).max().unwrap();
                round_trip = (round_trip * 7 + latest) / 8;
                let packets: Vec<String> = acked
                    .iter()
                    .map(|packet| match packet.arrives {
                        Some(at) if path.timestamps => {
                            format!("{}:{}", packet.number, at - behind)
                        }
                        _ => packet.number.to_string(),
                    })
                    .collect();
                let packets = packets.join(" ");
                self.call(format!(
                    "ack {now} {in_flight} {} {round_trip} {packets}",
                    u8::from(limited)
                ));
                if let Some(packet) = acked.iter().rev().find(|packet| packet.marked) {
                    self.call(format!("ce {now} {}", packet.number));
                }
                if !lost.is_empty() && random.random_bool(0.3) {
                    self.call("spurious".to_string());
                }
            } else if in_flight > 0 && flying.iter().all(|packet| packet.arrives.is_none()) {
                // Nothing left can be acknowledged, so a timer declares it lost.
                let numbers: Vec<String> = flying
                    .drain(..)
                    .map(|packet| packet.number.to_string())
                    .collect();
                in_flight = 0;
                self.call(format!(
                    "loss {now} 0 {} {}",
                    u8::from(numbers.len() > 2),
                    numbers.join(" ")
                ));
            }

            match random.random_range(0..400) {
                0 => {
                    bytes = [1200, 1350, 1452, 9000][random.random_range(0..4)];
                    self.call(format!("mtu {bytes}"));
                }
                1 => {
                    let delay = random.random_range(1..40) * MILLISECOND;
                    self.call(format!("frequency {} {delay}", random.random_range(1..20)));
                }
                2 => {
                    self.call("clone".to_string());
                }
                4 => behind = random.random_range(0..5 * SECOND),
                // The application goes quiet for a while.
                3 => now += random.random_range(1..20) * 100 * MILLISECOND,
                _ => {}
            }

            let mut at = now;
            let mut budget = if path.limited > 0 {
                random.random_range(0..=path.limited)
            } else {
                60
            };
            limited = false;
            let mut follows = false;
            loop {
                if budget == 0 {
                    let probe = self.replay.controller.metrics().probe_inflight;
                    if path.probes && probe.is_some_and(|target| in_flight < target) {
                        self.call(format!("filled {in_flight}"));
                        budget = 1;
                    } else {
                        limited = true;
                        self.call(format!("drained {in_flight}"));
                        break;
                    }
                }
                if in_flight + bytes > self.replay.controller.window() {
                    self.call("blocked".to_string());
                    break;
                }
                let larger = path.larger && follows && random.random_ratio(1, 8);
                let bytes = if larger { bytes + 252 } else { bytes };
                let paced = self.call(format!("pace {at} {bytes}"));
                if !larger && let Ok(ready) = paced.split(' ').next().unwrap().parse::<u64>() {
                    if ready >= now + tick {
                        break;
                    }
                    at = ready.max(at + 1);
                    continue;
                }
                in_flight += bytes;
                self.call(format!("sent {at} {bytes} {in_flight}"));
                let queued = free.saturating_sub(at) * rate / SECOND;
                let marked = path.marks && queued > path.queue / 2;
                let dropped = queued + bytes > path.queue
                    || path.lossy > 0 && random.random_ratio(1, path.lossy);
                let mut arrives = None;
                if !dropped {
                    free = free.max(at) + bytes * SECOND / rate;
                    let jitter = random.random_range(0..path.jitter);
                    arrives = Some(free + path.round_trip / 2 + jitter);
                }
                flying.push_back(Flying {
                    number: sent,
                    sent: at,
                    bytes,
                    arrives,
                    marked,
                });
                sent += 1;
                budget -= 1;
                follows = true;
            }
            now += tick;
        }
    }

    fn pacer(&mut self, seed: u64) {
        let mut random = Pcg32::seed_from_u64(seed);
        let rate =
            |random: &mut Pcg32| (random.next_u64() >> random.random_range(20..64)).to_string();
        let mut now = random.random_range(0..SECOND);
        let bits = rate(&mut random);
        self.call(format!(
            "pacer new {bits} {} {now}",
            random.random_range(0..200) * MILLISECOND
        ));
        for _ in 0..200 {
            // Mostly forward, but the clock may also be read out of order.
            let step = random.next_u64() >> random.random_range(34..64);
            now = if random.random_ratio(1, 20) {
                now.saturating_sub(step)
            } else {
                now + step
            };
            let bytes = random.next_u64() >> random.random_range(48..64);
            let call = match random.random_range(0..13) {
                0 => {
                    let bits = rate(&mut random);
                    format!(
                        "set {bits} {} {now}",
                        random.random_range(0..200) * MILLISECOND
                    )
                }
                1 => format!("available {now}"),
                2 => format!("preempt {now}"),
                3 => "cancel".to_string(),
                4..8 => format!("take {bytes} {now}"),
                8 => {
                    // Waits as long as it is told to, and then takes the packet.
                    let answer = self.call(format!("pacer ready {bytes} {now}"));
                    if let Ok(ready) = answer.split(' ').next().unwrap().parse() {
                        now = ready;
                    }
                    format!("take {bytes} {now}")
                }
                _ => format!("ready {bytes} {now}"),
            };
            self.call(format!("pacer {call}"));
        }
    }
}
