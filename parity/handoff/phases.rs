//! The steps of `rattle/moq_relay/src/phases.rt`, with moq-relay's own `supervise`, whose leases the script ends, and its own `drain`,
//! which couples the two drains.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::future::Future as _;
use std::pin::Pin;
use std::time::Duration;

use futures::FutureExt;
use futures::channel::oneshot;
use kio::clock::{Instant, sim};

use super::super::{Observer, Trigger};
use super::{Pair, WINDOW, dial, millis, pair, settle};
use crate::parity::{Random, check, with_stack};

thread_local! {
    /// Which session's task runs.
    static RUNS: Cell<Option<usize>> = const { Cell::new(None) };
    /// What each session's end report waits for, until it does.
    static REPORTS: RefCell<HashMap<usize, oneshot::Receiver<()>>> = RefCell::default();
}

/// Holds the end report of a session until the script lets it go. `fetch.sh` has `connection.rs` wait for this once the report is sent.
pub(crate) async fn reported() {
    let Some(at) = RUNS.get() else { return };
    let waits = REPORTS.with_borrow_mut(|it| it.remove(&at));
    if let Some(waits) = waits {
        let _ = waits.await;
    }
}

enum Phase {
    /// What ends this if it is dropped, and whether the drain has ended it.
    Pending(Box<dyn std::any::Any>, sim::JoinHandle<()>),
    Open,
    Closed,
    Gone,
}

struct One {
    /// 0 for the clients' drain, and 1 for the links'.
    side: usize,
    /// The place in the order in which that drain numbers them.
    number: u64,
    /// 0 for a client, 1 for a relay that connected, and 2 for one that this one dialed.
    role: u8,
    phase: Phase,
    pair: Option<Pair>,
    lease: Option<moq_auth::lease::Producer>,
    /// Ends the end report if it is dropped.
    report: Option<oneshot::Sender<()>>,
    was_told: bool,
    /// When its own time to reconnect is up.
    by: Option<Instant>,
}

struct Relay {
    /// The clients' and the links', or one for all.
    sides: Vec<Side>,
    all: Vec<One>,
    next: u64,
}

struct Side {
    trigger: Trigger,
    observer: Observer,
    drained: Pin<Box<dyn Future<Output = super::super::Drained>>>,
    result: Option<super::super::Drained>,
}

impl Side {
    fn new(trigger: Trigger, observer: Observer) -> Side {
        let waits = observer.clone();
        Side {
            trigger,
            observer,
            drained: Box::pin(async move { waits.drained().await }),
            result: None,
        }
    }

    fn is_late(&self) -> bool {
        self.observer
            .deadline()
            .is_some_and(|it| it <= Instant::now())
    }
}

fn is_reporting(at: usize) -> bool {
    REPORTS.with_borrow(|it| !it.contains_key(&at))
}

impl Relay {
    async fn serve(&mut self, at: usize) {
        let role = self.all[at].role;
        let observer = self.sides[self.all[at].side].observer.clone();
        let mut serving = match role {
            2 => observer.serve_link(),
            _ => observer.serve(),
        };
        let pair = pair().await;
        settle().await;
        let (report, waits) = oneshot::channel();
        REPORTS.with_borrow_mut(|it| it.insert(at, waits));
        if role == 2 {
            let session: crate::connection::Session = pair.local.clone().into();
            drop(sim::spawn(async move {
                let mut shutdown = serving.shutdown.clone();
                tokio::select! {
                    biased;
                    _ = session.closed() => {}
                    () = shutdown.started() => serving.drain_dialed(Some(&session), None).await,
                }
                session.closed().await;
                serving.closed();
                RUNS.set(Some(at));
                reported().await;
            }));
        } else {
            let all = moq_net::Prefixes::all();
            let mut grant = moq_auth::Grant::new(all.clone(), all);
            grant.link = (role == 1).then_some(moq_auth::Link::Peer);
            let (producer, consumer) = moq_auth::lease::Producer::new(grant);
            let lease = crate::auth::Lease::new("/", consumer).expect("a lease");
            let mut task = Box::pin(crate::connection::supervise(
                pair.local.clone(),
                lease,
                serving,
                None,
            ));
            drop(sim::spawn(async move {
                let _ = std::future::poll_fn(|context| {
                    RUNS.set(Some(at));
                    task.as_mut().poll(context)
                })
                .await;
            }));
            self.all[at].lease = Some(producer);
        }
        let one = &mut self.all[at];
        one.report = Some(report);
        one.pair = Some(pair);
        one.phase = Phase::Open;
        one.number = self.next;
        self.next += 1;
    }
}

async fn run(script: &[u8]) -> String {
    let mut out = String::new();
    let Some((first, steps)) = script.split_first() else {
        return out;
    };
    REPORTS.with_borrow_mut(HashMap::clear);
    let (mut trigger, observer) = Observer::new(WINDOW);
    let mut sides = Vec::new();
    // As `relay.rs` makes them.
    if first % 2 == 1 {
        let window = [300, 1000, 2000][usize::from(first / 2 % 3)];
        let (last, peers) = Observer::new(Duration::from_millis(window));
        let peers = peers.with_external(&observer);
        trigger.cluster = Some(peers.clone());
        sides.push(Side::new(last, peers));
    }
    sides.insert(0, Side::new(trigger.clone(), observer.clone()));
    let mut over = sim::spawn(crate::relay::drain(trigger, observer, None));
    let mut is_over = false;
    let last = sides.len() - 1;
    let mut relay = Relay {
        sides,
        all: Vec::new(),
        next: 0,
    };
    let start = Instant::now();
    let mut now = Duration::ZERO;
    settle().await;
    for byte in steps {
        let (step, rest) = (byte % 16, usize::from(byte / 16));
        let at = if relay.all.is_empty() {
            0
        } else {
            rest % relay.all.len()
        };
        let mut left_by_itself = None;
        match step {
            0 | 1 => {
                now += Duration::from_millis(50 * (rest as u64 + 1));
                let until = start.saturating_add(now);
                // It tells what happens at each deadline on the way.
                let mut stops: Vec<_> = (relay.sides.iter())
                    .filter_map(|it| it.observer.deadline())
                    .chain(relay.all.iter().filter_map(|it| it.by))
                    .filter(|it| *it > Instant::now() && *it <= until)
                    .collect();
                stops.sort();
                stops.dedup();
                for stop in stops {
                    kio::clock::sleep_until(stop).await;
                    settle().await;
                    for side in 0..relay.sides.len() {
                        changes(&mut out, &mut relay, side, None);
                    }
                }
                kio::clock::sleep_until(until).await;
            }
            2 => relay.sides[0].trigger.start(),
            3 => relay.sides[last].trigger.start(),
            4..=8 => {
                let role = [0, 1, 0, 1, 2][usize::from(step) - 4];
                let side = if step < 6 { 0 } else { last };
                let it = &relay.sides[side];
                // moq serves whoever comes after the deadline while others leave, and closes it at once.
                let admitted = (it.observer.admission.enter())
                    .filter(|_| !it.is_late() && it.result.is_none());
                match admitted {
                    None => out.push_str("refused "),
                    Some(admitted) => {
                        let observer = it.observer.clone();
                        let (held, waits): (Box<dyn std::any::Any>, _) = if role == 2 {
                            let (sender, waits) = dial(&observer);
                            (Box::new(sender), waits)
                        } else {
                            let waits = sim::spawn(async move {
                                let _ = observer.until_deadline(std::future::pending::<()>()).await;
                            });
                            (Box::new(admitted), waits)
                        };
                        relay.all.push(One {
                            side,
                            number: relay.next,
                            role,
                            phase: Phase::Pending(held, waits),
                            pair: None,
                            lease: None,
                            report: None,
                            was_told: false,
                            by: None,
                        });
                        relay.next += 1;
                        if rest < 12 {
                            relay.serve(relay.all.len() - 1).await;
                        }
                    }
                }
            }
            _ if relay.all.is_empty() => {}
            _ if matches!(relay.all[at].phase, Phase::Gone) => {}
            9 if matches!(relay.all[at].phase, Phase::Pending(..)) => relay.serve(at).await,
            10 if matches!(relay.all[at].phase, Phase::Open) => {
                let pair = relay.all[at].pair.as_mut().expect("a session");
                pair.reader = None;
                pair.peer.abort(moq_net::Error::Closed);
                left_by_itself = Some(at);
            }
            10 if matches!(relay.all[at].phase, Phase::Closed) => {}
            11 if matches!(relay.all[at].phase, Phase::Pending(..) | Phase::Closed) => {
                relay.all[at].phase = Phase::Gone;
                relay.all[at].report = None;
            }
            // Only a session that was accepted has a lease.
            12 | 13 => {
                if let Some(lease) = relay.all[at].lease.take() {
                    lease.revoke(moq_auth::lease::Reason::Reconnect);
                    relay.all[at].by = Some(Instant::now().saturating_add(WINDOW));
                }
            }
            14 | 15 => {
                let one = &mut relay.all[at];
                if matches!(one.phase, Phase::Open) && one.role == 2 {
                    let pair = one.pair.as_mut().expect("a session");
                    pair.reader = None;
                    if step == 14 {
                        super::read(pair).await;
                    }
                }
            }
            _ => out.push_str("skip "),
        }
        settle().await;
        for side in 0..relay.sides.len() {
            changes(&mut out, &mut relay, side, left_by_itself);
        }
        for (at, side) in relay.sides.iter_mut().enumerate() {
            if side.result.is_none() {
                side.result = side.drained.as_mut().now_or_never();
            }
            let tally = side.observer.tally();
            // moq counts a link from its first dial on, and ours once it serves.
            let dials = (relay.all.iter())
                .filter(|it| {
                    it.side == at && it.role == 2 && matches!(it.phase, Phase::Pending(..))
                })
                .count();
            let (name, open) = (["clients", "links"][at], tally.open - dials);
            write!(out, "{name} open {open} ending {} ", tally.ending).expect("a string");
            if let Some(it) = side.result {
                write!(
                    out,
                    "forced {} links {} ending {} after {} ",
                    it.forced,
                    it.forced_links,
                    it.ending,
                    millis(it.elapsed)
                )
                .expect("a string");
            }
        }
        is_over = is_over || (&mut over).now_or_never().is_some();
        if is_over {
            out.push_str("over ");
        }
        out.push('\n');
    }
    out
}

/// What happened in this drain since the last step, in the order in which ours says so.
fn changes(out: &mut String, relay: &mut Relay, side: usize, left_by_itself: Option<usize>) {
    let is_late = relay.sides[side].is_late();
    let mut order: Vec<usize> = (0..relay.all.len())
        .filter(|at| relay.all[*at].side == side)
        .collect();
    order.sort_by_key(|at| relay.all[*at].number);
    for &at in &order {
        let one = &mut relay.all[at];
        if let Phase::Pending(_, waits) = &one.phase
            && one.role == 2
            && waits.is_finished()
        {
            write!(out, "close {at} ").expect("a string");
            one.phase = Phase::Gone;
        }
        let Some(pair) = &one.pair else { continue };
        let waiter = kio::Waiter::noop();
        if !one.was_told
            && let std::task::Poll::Ready(Ok(goaway)) = pair.peer.draining().poll(&waiter)
        {
            one.was_told = true;
            let left = goaway.timeout().expect("a deadline");
            write!(out, "goaway {at} left {} ", millis(left)).expect("a string");
        }
    }
    // Before the drain's deadline, those that have to reconnect go by their own.
    if !is_late {
        order.sort_by_key(|at| (relay.all[*at].role == 2, relay.all[*at].by, *at));
    }
    for &at in &order {
        let one = &mut relay.all[at];
        match &one.phase {
            Phase::Pending(_, waits) if waits.is_finished() => {
                write!(out, "close {at} ").expect("a string");
                one.phase = Phase::Gone;
            }
            Phase::Open if is_reporting(at) => {
                one.phase = Phase::Closed;
                if left_by_itself != Some(at) {
                    let is_released = one.role == 2 && !is_late;
                    let word = if is_released { "release" } else { "close" };
                    write!(out, "{word} {at} ").expect("a string");
                }
            }
            _ => {}
        }
    }
}

#[test]
fn phases() {
    let make = |random: &mut Random| {
        let count = 1 + random.below(32);
        let mut script = vec![random.below(6) as u8];
        script.extend((0..count).map(|_| {
            let step = random.pick(&[
                0, 0, 0, 1, 2, 3, 4, 4, 4, 5, 5, 6, 7, 7, 8, 8, 8, 9, 9, 10, 11, 11, 12, 12, 13, 14,
                14, 15,
            ]);
            step + 16 * random.below(16) as u8
        }));
        // Half of them end the relay: time for whoever has to reconnect, both drains, time to close the rest, and the reports.
        if random.below(2) == 0 {
            script.extend([0xf0, 0x40, 0x03, 0xf0, 0xf0, 0xf0]);
            script.extend((0..8).map(|at| 11 + 16 * at));
        }
        script
    };
    let real = |script: &[u8]| sim::run_seeded(1, run(script));
    with_stack(|| check("phases", make, real, translated::phases));
}
