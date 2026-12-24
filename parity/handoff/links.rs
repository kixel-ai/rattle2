//! The steps of `rattle/moq_relay/src/links.rt`, with moq-relay's own `supervise_remote` in its simulator. Its peer is a relay too, whose
//! answers the script gives.

use std::cell::{Cell, RefCell};
use std::fmt::Write as _;
use std::rc::Rc;
use std::time::Duration;

use futures::FutureExt;
use kio::clock::{Instant, sim};

mod dials;

use super::{Cluster, Credential, DialTarget};
use crate::auth::Admission;
use crate::parity::{Random, check, with_stack};

thread_local! {
    /// How long the next wait is, in 32nds of the longest.
    static DIE: Cell<u32> = const { Cell::new(0) };
}

/// What the relay waits between dials, instead of a random part of `ceiling`. The steps before it took some microseconds each, so it is
/// that much shorter, to end in the same 50 ms as ours.
pub(super) fn wait(ceiling: Duration) -> Duration {
    (ceiling * DIE.get() / 32).saturating_sub(Duration::from_millis(3))
}

const WINDOW: Duration = Duration::from_millis(1000);

async fn settle() {
    kio::clock::sleep(Duration::from_micros(100)).await;
}

type Leases = Rc<RefCell<Vec<(u64, moq_auth::lease::Producer)>>>;

struct Peer {
    admissions: crate::auth::Admissions,
    /// The admission that waits for an answer, with the number of the connection that it is for.
    pending: Option<(u64, Admission)>,
    /// What the live connection was asked before that, and has no answer.
    older: Option<Admission>,
    leases: Leases,
    /// The number of the next connection, and of the live one.
    next: u64,
    live: u64,
    state: &'static str,
}

fn grant(leases: &Leases, id: u64, admission: Admission) {
    let all = moq_net::Prefixes::all();
    let mut grant = moq_auth::Grant::new(all.clone(), all);
    grant.link = Some(moq_auth::Link::Peer);
    let (producer, consumer) = moq_auth::lease::Producer::new(grant);
    leases.borrow_mut().push((id, producer));
    admission.grant(consumer);
}

impl Peer {
    /// Tells what the relay asks for now.
    async fn look(&mut self, out: &mut String) {
        let mut asked = Vec::new();
        while let Some(admission) = self.admissions.next().now_or_never().flatten() {
            asked.push(admission);
        }
        // With a new connection on its way, moq gives the live one the token too, and ignores the answer.
        let is_dialing = asked.iter().any(|it| !it.attached());
        for admission in asked {
            if admission.attached() && is_dialing {
                grant(&self.leases, self.live, admission);
                continue;
            }
            match self.pending.take() {
                Some((_, old)) if old.attached() => self.older = Some(old),
                Some((id, old)) => {
                    assert!(!admission.attached());
                    self.is_dropped(out, id, old).await;
                }
                None => self.older = None,
            }
            if admission.attached() {
                out.push_str("ask ");
                self.state = "asked";
                self.pending = Some((self.live, admission));
            } else {
                write!(out, "dial {} ", self.next).expect("a string");
                self.state = "replacing";
                self.pending = Some((self.next, admission));
                self.next += 1;
            }
        }
    }

    /// Sees that the relay has closed a connection that isn't set up. The peer would find that out only once it admits it.
    async fn is_dropped(&self, out: &mut String, id: u64, admission: Admission) {
        write!(out, "drop {id} ").expect("a string");
        let leases = Leases::default();
        grant(&leases, id, admission);
        settle().await;
        let leases = leases.borrow();
        assert!(
            leases[0].1.closed().now_or_never().is_some(),
            "{id} is open"
        );
    }

    /// The connections that the peer has.
    fn open(&self) -> Vec<u64> {
        let mut open = Vec::new();
        for (id, lease) in self.leases.borrow().iter() {
            if lease.closed().now_or_never().is_none() && !open.contains(id) {
                open.push(*id);
            }
        }
        open
    }
}

async fn run(script: &[u8]) -> String {
    let mut out = String::new();
    let net = crate::sim::Net::new();
    let spawn = |options| {
        let (cluster, driver) = Cluster::new(options).expect("a cluster");
        drop(sim::spawn(
            async move { driver.run().await.expect("a driver") },
        ));
        cluster
    };
    let b = spawn(net.options("b", &[]));
    let (auth, admissions) = crate::auth::Auth::embedded("b");
    let _accepted = net.relay("b", &b, &auth, &crate::shutdown::Observer::disabled());

    let (trigger, shutdown) = crate::shutdown::Observer::new(WINDOW);
    let mut options = net.options("a", &[]);
    options.shutdown = Some(shutdown.clone());
    let mut connect = moq_tokio::connect::Config::default();
    connect.version = vec!["moq-lite-07".parse().expect("a version")];
    let a = spawn(options).with_connect(connect, Default::default());
    let target = DialTarget::parse(&net.url("b")).expect("a target");
    let key = target.key.clone();
    let own = tokio::sync::watch::Sender::new(DialTarget {
        token: Some("0".to_owned()),
        ..target
    });
    let credential = Credential::new(
        own.subscribe(),
        &tokio::sync::watch::Sender::new(None).subscribe(),
    );
    let dial = a.shared.nodes.dial(&key);
    let _link = sim::spawn(a.clone().supervise_remote(credential, dial));
    // A client that stays, for which a stopping relay keeps its links.
    let _client = shutdown.serve();

    let mut peer = Peer {
        admissions,
        pending: None,
        older: None,
        leases: Rc::default(),
        next: 1,
        live: 0,
        state: "settled",
    };
    let first = peer.admissions.next().await.expect("a dial");
    grant(&peer.leases, 0, first);
    settle().await;
    assert_eq!(peer.open(), [0]);

    let start = Instant::now();
    let mut now = Duration::ZERO;
    for (at, byte) in script.iter().enumerate() {
        let rest = u32::from(byte / 8);
        let is_fresh = peer.pending.as_ref().is_some_and(|(_, it)| !it.attached());
        // It answers the token before the newest, if there is one.
        let is_late = rest % 2 == 1 && peer.pending.as_ref().is_some_and(|(_, it)| it.attached());
        match byte % 8 {
            step @ (3 | 4) if is_late => {
                if let Some(it) = peer.older.take() {
                    if step == 3 {
                        grant(&peer.leases, peer.live, it);
                    } else {
                        it.refuse(crate::auth::Error::Refused(Default::default()));
                    }
                    settle().await;
                    peer.look(&mut out).await;
                }
            }
            0 => {
                now += Duration::from_millis(50 * (u64::from(rest) + 1));
                kio::clock::sleep_until(start.saturating_add(now)).await;
                settle().await;
                peer.look(&mut out).await;
            }
            1 | 2 => {
                own.send_modify(|it| it.token = (byte % 8 == 1).then(|| format!("{}", at + 1)));
                settle().await;
                peer.look(&mut out).await;
            }
            3 => {
                if let Some((id, admission)) = peer.pending.take() {
                    grant(&peer.leases, id, admission);
                    peer.state = "settled";
                    settle().await;
                    if is_fresh {
                        write!(out, "goaway {} ", peer.live).expect("a string");
                        peer.live = id;
                    }
                }
            }
            4 => {
                DIE.set(rest);
                if let Some((id, admission)) = peer.pending.take() {
                    admission.refuse(crate::auth::Error::Refused(Default::default()));
                    if is_fresh {
                        peer.state = "waiting";
                        write!(out, "drop {id} ").expect("a string");
                    }
                    settle().await;
                    peer.look(&mut out).await;
                }
            }
            // The generator puts this after each replacement, as the old connection carries nothing, so it is closed at once.
            5 => {
                assert_eq!(peer.open(), [peer.live]);
                write!(out, "left {rest} ").expect("a string");
            }
            6 => unreachable!("the relay redials by itself"),
            _ => {
                trigger.start();
                settle().await;
                peer.look(&mut out).await;
                if let Some((id, it)) = peer.pending.take().filter(|(_, it)| !it.attached()) {
                    peer.is_dropped(&mut out, id, it).await;
                }
                out.push('\n');
                assert_eq!(peer.open(), [peer.live]);
                let deadline = shutdown.deadline().expect("it stops");
                while peer.open() == [peer.live] {
                    kio::clock::sleep(Duration::from_millis(1)).await;
                }
                let took = Instant::now()
                    .saturating_duration_since(deadline.checked_sub(WINDOW).expect("a start"));
                // Within a step of the loop.
                assert!(
                    took >= WINDOW && took < WINDOW + Duration::from_millis(3),
                    "{took:?}"
                );
                write!(out, "leg {} in {} ", peer.live, WINDOW.as_millis()).expect("a string");
                return out;
            }
        }
        // The peer's own view, and the relay's.
        let listed = a.peers().snapshot().peers[0].connections.len();
        assert_eq!(listed, 1, "one connection serves");
        let mut open = peer.open();
        open.retain(|it| *it != peer.live);
        writeln!(
            out,
            "live {} {} leaving {} ",
            peer.live,
            peer.state,
            u8::from(just_left(script, at))
        )
        .expect("a string");
        assert!(open.is_empty(), "{open:?}");
    }
    out
}

/// Whether the generator says in the next step that one left, which moq closed already.
fn just_left(script: &[u8], at: usize) -> bool {
    script[at] % 8 == 3 && script.get(at + 1).is_some_and(|it| it % 8 == 5)
}

/// Scripts whose steps make sense, which our own link says.
fn make(random: &mut Random) -> Vec<u8> {
    let mut script = Vec::new();
    let mut has_token = true;
    for _ in 0..1 + random.below(20) {
        let step = random.pick(&[0, 0, 0, 1, 1, 2, 3, 3, 3, 4, 4, 7]);
        match step {
            1 | 2 => {
                // Any connection can take a token, but none can lose it, for which there has to be one.
                if step == 2 && !has_token {
                    continue;
                }
                has_token = step == 1;
                script.push(step);
            }
            3 => {
                script.push(3 + 8 * random.below(2) as u8);
                let answer = translated::link(&script);
                let text = std::str::from_utf8(answer.bytes()).expect("text");
                let last = text.lines().last().expect("a line");
                if let Some(rest) = last.strip_prefix("goaway ") {
                    let old: u8 = rest
                        .split(' ')
                        .next()
                        .and_then(|it| it.parse().ok())
                        .expect("a number");
                    script.push(5 + 8 * old);
                }
            }
            7 if random.below(4) == 0 => {
                script.push(15);
                return script;
            }
            7 => {}
            _ => script.push(step + 8 * random.below(32) as u8),
        }
    }
    if script.is_empty() {
        script.push(0);
    }
    script
}

#[test]
fn links() {
    let real = |script: &[u8]| sim::run_seeded(1, run(script));
    with_stack(|| check("link", make, real, translated::link));
}
