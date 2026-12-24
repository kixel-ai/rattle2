//! The steps of `rattle/moq_relay/src/drains.rt`, with moq-relay's own `Observer` and sessions over memory, on its simulated clock.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::rc::Rc;
use std::time::Duration;

use futures::FutureExt;
use kio::clock::{Instant, sim};

use super::{Observer, Serving};
use crate::parity::{Random, check, with_stack};

const WINDOW: Duration = Duration::from_millis(1000);

/// Lets all others go on for as long as they can, while time stands still.
async fn settle() {
    for _ in 0..400 {
        sim::yield_now().await;
    }
}

fn millis(it: Duration) -> u64 {
    it.as_millis() as u64
}

/// A session, with the side of its peer.
struct Pair {
    peer: moq_net::Session,
    local: moq_net::Session,
    /// The peer reads this through the link, while it is there.
    reader: Option<moq_net::track::Subscriber>,
    remote: moq_net::origin::Producer,
    _keep: Vec<Box<dyn std::any::Any>>,
}

async fn pair() -> Pair {
    let published = crate::sim::origin();
    let route = published
        .route("b", moq_net::origin::RouteOptions::default())
        .expect("a route");
    let track = route
        .broadcast()
        .create_track("t", moq_net::track::Info::default())
        .expect("a track");
    let remote = crate::sim::origin();
    // Which tells the peer how long it has, unlike moq-lite.
    let version: moq_net::Version = "moq-transport-22".parse().expect("a version");
    let mut config = moq_net::transport::memory::Config::default();
    config.protocol = Some(version.alpn().to_string());
    let (client, server) = moq_net::transport::memory::pair(config);
    let accept = async {
        let handshake = moq_net::Server::new()
            .with_versions(version.into())
            .handshake(moq_net::clock::Instant::now(), server)
            .await
            .expect("a handshake");
        let (session, driver) = handshake
            .with_subscriber(remote.clone())
            .ok()
            .await
            .expect("a session");
        drop(sim::spawn(async move {
            let _ = moq_net::clock::run(driver).await;
        }));
        session
    };
    let connect = async {
        let (session, driver) = moq_net::Client::new()
            .with_versions(version.into())
            .with_publisher(published.consume())
            .connect(moq_net::clock::Instant::now(), client)
            .await
            .expect("a session");
        drop(sim::spawn(async move {
            let _ = moq_net::clock::run(driver).await;
        }));
        session
    };
    let (peer, local) = futures::join!(accept, connect);
    Pair {
        peer,
        local,
        reader: None,
        remote,
        _keep: vec![Box::new((published, route, track))],
    }
}

/// A link whose first dial is still running, as `cluster.rs` has it, until the sender is dropped.
fn dial(observer: &Observer) -> (futures::channel::oneshot::Sender<()>, sim::JoinHandle<()>) {
    let (network, dials) = moq_tokio::sim::Network::new();
    let mut config = moq_tokio::client::Config::default();
    config.sim = Some(moq_tokio::client::Sim::Network(network));
    let client = config
        .init()
        .expect("a client")
        .with_publisher(crate::sim::origin().consume());
    let link = client.connect("https://peer/".parse::<url::Url>().expect("a URL"));
    let serving = observer.serve_link();
    let (sender, ended) = futures::channel::oneshot::channel::<()>();
    let waits = sim::spawn(async move {
        let _dials = dials;
        let mut shutdown = serving.shutdown.clone();
        tokio::select! {
            biased;
            _ = ended => {}
            () = async {
                shutdown.started().await;
                serving.drain_link(link).await;
            } => {}
        }
    });
    (sender, waits)
}

enum Phase {
    /// What ends this if it is dropped, and whether the drain has ended it.
    Pending(Box<dyn std::any::Any>, sim::JoinHandle<()>),
    Open,
    Closed,
    Gone,
}

struct One {
    /// The place in the order in which our drain numbers them.
    number: u64,
    role: u8,
    phase: Phase,
    pair: Option<Pair>,
    /// `Serving` once the relay's own task is done with the session.
    done: Rc<RefCell<Option<Serving>>>,
    was_told: bool,
}

struct Relay {
    trigger: super::Trigger,
    observer: Observer,
    all: Vec<One>,
    next: u64,
}

impl Relay {
    /// What `connection.rs` does with a session, or `cluster.rs` with a link: it waits for the drain, and does it.
    async fn serve(&mut self, at: usize) {
        let mut serving = match self.all[at].role {
            0 => self.observer.serve(),
            1 => {
                let mut serving = self.observer.serve();
                serving.accepted_link();
                serving
            }
            _ => self.observer.serve_link(),
        };
        let pair = pair().await;
        // A session that closes before its first streams are there may have no GOAWAY.
        settle().await;
        let session: crate::connection::Session = pair.local.clone().into();
        let done = self.all[at].done.clone();
        let is_dialed = self.all[at].role == 2;
        drop(sim::spawn(async move {
            let mut shutdown = serving.shutdown.clone();
            tokio::select! {
                biased;
                _ = session.closed() => {}
                () = shutdown.started() => match is_dialed {
                    true => serving.drain_dialed(Some(&session), None).await,
                    false => serving.drain(&session).await,
                },
            }
            session.closed().await;
            serving.closed();
            *done.borrow_mut() = Some(serving);
        }));
        self.all[at].pair = Some(pair);
        self.all[at].phase = Phase::Open;
        self.all[at].number = self.next;
        self.next += 1;
    }
}

async fn run(script: &[u8]) -> String {
    let mut out = String::new();
    let (trigger, observer) = Observer::new(WINDOW);
    let mut drained = std::pin::pin!({
        let observer = observer.clone();
        async move { observer.drained().await }
    });
    let mut result = None;
    let mut relay = Relay {
        trigger,
        observer,
        all: Vec::new(),
        next: 0,
    };
    let start = Instant::now();
    let mut now = Duration::ZERO;
    for byte in script {
        let (step, rest) = (byte % 8, usize::from(byte / 8));
        let at = if relay.all.is_empty() {
            0
        } else {
            rest % relay.all.len()
        };
        let is_late = relay
            .observer
            .deadline()
            .is_some_and(|it| it <= Instant::now());
        let mut left_by_itself = None;
        match step {
            0 => {
                now += Duration::from_millis(50 * (rest as u64 + 1));
                kio::clock::sleep_until(start.saturating_add(now)).await;
            }
            1 => relay.trigger.start(),
            2 => {
                let role = (rest % 3) as u8;
                // The listener refuses it, as the relay stopped or its drain is over.
                let admitted = relay
                    .observer
                    .admission
                    .enter()
                    .filter(|_| !is_late && result.is_none());
                match admitted {
                    None => out.push_str("refused "),
                    Some(admitted) => {
                        let observer = relay.observer.clone();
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
                            number: relay.next,
                            role,
                            phase: Phase::Pending(held, waits),
                            pair: None,
                            done: Rc::default(),
                            was_told: false,
                        });
                        relay.next += 1;
                        if rest < 16 {
                            let at = relay.all.len() - 1;
                            relay.serve(at).await;
                        }
                    }
                }
            }
            _ if relay.all.is_empty() => {}
            3 if matches!(relay.all[at].phase, Phase::Pending(..)) => relay.serve(at).await,
            4 if matches!(relay.all[at].phase, Phase::Open) => {
                let pair = relay.all[at].pair.as_mut().expect("a session");
                pair.reader = None;
                pair.peer.abort(moq_net::Error::Closed);
                left_by_itself = Some(at);
            }
            5 if matches!(relay.all[at].phase, Phase::Pending(..) | Phase::Closed) => {
                relay.all[at].phase = Phase::Gone;
                *relay.all[at].done.borrow_mut() = None;
            }
            6 | 7 if matches!(relay.all[at].phase, Phase::Open) && relay.all[at].role == 2 => {
                let pair = relay.all[at].pair.as_mut().expect("a session");
                pair.reader = None;
                if step == 6 {
                    let mut broadcast = pair
                        .remote
                        .consume()
                        .follow("b", None)
                        .expect("a broadcast");
                    let broadcast = broadcast
                        .available()
                        .await
                        .expect("open")
                        .expect("announced");
                    let track = broadcast.track("t").expect("a track");
                    pair.reader = Some(track.subscribe(None).await.expect("a reader"));
                }
            }
            4 if matches!(relay.all[at].phase, Phase::Closed) => {}
            6 | 7 => {}
            _ if matches!(relay.all[at].phase, Phase::Gone) => {}
            _ => out.push_str("skip "),
        }
        settle().await;
        tell(&mut out, &mut relay, left_by_itself);
        if result.is_none() {
            result = drained.as_mut().now_or_never();
        }
        let tally = relay.observer.tally();
        // moq counts a link from its first dial on, and ours once it serves.
        let dials = (relay.all.iter())
            .filter(|it| it.role == 2 && matches!(it.phase, Phase::Pending(..)))
            .count();
        let open = tally.open - dials;
        write!(out, "open {open} ending {} ", tally.ending).expect("a string");
        if let Some(it) = result {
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
        out.push('\n');
    }
    out
}

/// What happened since the last step, in the order in which our drain says so.
fn tell(out: &mut String, relay: &mut Relay, left_by_itself: Option<usize>) {
    let is_late = relay
        .observer
        .deadline()
        .is_some_and(|it| it <= Instant::now());
    let mut order: Vec<usize> = (0..relay.all.len()).collect();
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
        if one.was_told {
            continue;
        }
        let waiter = kio::Waiter::noop();
        if let std::task::Poll::Ready(Ok(goaway)) = pair.peer.draining().poll(&waiter) {
            one.was_told = true;
            let left = goaway.timeout().expect("a deadline");
            write!(out, "goaway {at} left {} ", millis(left)).expect("a string");
        }
    }
    for &at in &order {
        let one = &mut relay.all[at];
        match &one.phase {
            Phase::Pending(_, waits) if waits.is_finished() => {
                write!(out, "close {at} ").expect("a string");
                one.phase = Phase::Gone;
            }
            Phase::Open if one.done.borrow().is_some() => {
                one.phase = Phase::Closed;
                if left_by_itself != Some(at) {
                    let word = if is_late { "close" } else { "release" };
                    write!(out, "{word} {at} ").expect("a string");
                }
            }
            _ => {}
        }
    }
}

#[test]
fn drains() {
    let make = |random: &mut Random| {
        let count = 1 + random.below(20);
        (0..count)
            .map(|_| {
                random.pick(&[0, 0, 1, 2, 2, 2, 3, 4, 5, 5, 6, 7]) + 8 * random.below(24) as u8
            })
            .collect()
    };
    let real = |script: &[u8]| sim::run_seeded(1, run(script));
    with_stack(|| check("drain", make, real, translated::drain));
}
