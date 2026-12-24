//! The steps of `rattle/moq_relay/src/dials.rt`, with moq-relay's own `Mesh`. The dials never run: each is here as the task that
//! would, and gives up when that is taken out.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::time::Duration;

use kio::clock::sim;
use url::Url;

use super::super::{
    Cluster, DialCommand, DialCommands, DialMap, DialSource, DialTarget, Mesh, PeerKey, dialer,
};
use crate::parity::{Random, check, with_stack};

const PEERS: u8 = 6;

fn name(peer: u8) -> String {
    format!("https://p{peer}.example/")
}

fn target(peer: u8, byte: u8) -> DialTarget {
    let mut it = DialTarget::parse(&name(peer)).expect("a target");
    match byte % 3 {
        0 => {}
        1 => it.upstream = true,
        _ => it.fingerprint = Some("ff".to_owned()),
    }
    match byte / 3 % 4 {
        0 => {}
        1 => it.cost = Some(3),
        2 => it.url = Url::parse(&format!("{}other", name(peer))).expect("a URL"),
        _ => it.urls = vec![Url::parse("https://second.example/").expect("a URL")],
    }
    it.token = match byte / 12 % 3 {
        0 => None,
        it => Some(it.to_string()),
    };
    it
}

fn show(mesh: &Mesh, had: &mut BTreeMap<u8, (u64, Option<kio::TaskKey>)>) -> String {
    let mut peers = String::new();
    for peer in 0..PEERS {
        let had = had.entry(peer).or_default();
        let Some(entry) = mesh.dialed.entries.get(&PeerKey::canonicalize(&name(peer))) else {
            continue;
        };
        if had.1 != Some(entry.task) {
            *had = (had.0 + 1, Some(entry.task));
        }
        let to = (0..36).find(|it| *entry.target.borrow() == target(peer, *it));
        let to = to.expect("one of the script's targets");
        write!(peers, "peer {peer} to {to} dial {} ", had.0).expect("a string");
        if entry.target.is_closed() {
            peers.push_str("over ");
        }
    }
    format!("run {} {peers}\n", mesh.dialed.tasks.len())
}

async fn run(script: &[u8]) -> String {
    let mut out = String::new();
    let (trigger, shutdown) = crate::shutdown::Observer::new(Duration::from_secs(1));
    let net = crate::sim::Net::new();
    let mut options = net.options("a", &[]);
    options.shutdown = Some(shutdown.clone());
    let (cluster, _driver) = Cluster::new(options).expect("a cluster");
    let mut mesh = Mesh {
        peers: cluster.shared.dialers.peers.consume().into(),
        cluster,
        token: tokio::sync::watch::Sender::new(None).subscribe(),
        dialed: DialMap::new(Some(PeerKey::canonicalize(&name(PEERS - 1)))),
        sources: kio::Tasks::new(),
        commands: DialCommands::default(),
    };
    let mut had = BTreeMap::new();
    let mut steps = script.iter().skip(1);
    while let Some(byte) = steps.next() {
        let rest = byte / 8;
        let key = PeerKey::canonicalize(&name(rest % PEERS));
        match byte % 8 {
            step @ (0 | 1 | 6) => {
                let mut desired = HashMap::new();
                for peer in 0..PEERS {
                    if (rest >> peer.min(4)) % 2 == 1 {
                        let Some(to) = steps.next() else { break };
                        let to = target(peer, *to);
                        desired.insert(to.key.clone(), to);
                    }
                }
                match step {
                    0 => mesh.apply(DialCommand::Api(desired)),
                    1 => mesh.apply(DialCommand::Handles(desired)),
                    // moq reads these once, at the start.
                    _ if shutdown.deadline().is_some() => {}
                    _ => {
                        let mut dial = dialer(&mesh.cluster, &mesh.token);
                        mesh.dialed
                            .reconcile(DialSource::Static, &desired, &mut dial);
                    }
                }
            }
            2 | 3 => {
                let Some(to) = steps.next() else { break };
                mesh.apply(DialCommand::Found(Box::new(target(rest % PEERS, *to))));
                if shutdown.deadline().is_some() || rest % PEERS == PEERS - 1 {
                    out.push_str("no ");
                }
            }
            4 => mesh.apply(DialCommand::Lost(key)),
            5 => {
                if let Some(entry) = mesh.dialed.entries.get(&key) {
                    drop(mesh.dialed.tasks.remove(entry.task));
                }
            }
            _ => {
                trigger.start();
            }
        }
        out.push_str(&show(&mesh, &mut had));
    }
    out
}

/// Scripts whose targets differ little from one step to the next, as only then does a dial go on.
fn make(random: &mut Random) -> Vec<u8> {
    let mut script = vec![0];
    let mut last = 0;
    for _ in 0..1 + random.below(20) {
        let step = random.pick(&[0, 0, 0, 1, 1, 2, 2, 3, 4, 4, 5, 5, 6]);
        let rest = random.below(32) as u8;
        let step = if random.below(60) == 0 { 7 } else { step };
        script.push(step + 8 * rest);
        let count = match step {
            0 | 1 | 6 => (0..PEERS)
                .filter(|it| (rest >> it.min(&4)) % 2 == 1)
                .count(),
            2 | 3 => 1,
            _ => 0,
        };
        for _ in 0..count {
            last = match random.below(8) {
                0 => random.below(36) as u8,
                1 => (last + 3) % 36,
                2 | 3 => (last + 12) % 36,
                _ => last,
            };
            script.push(last);
        }
    }
    script
}

#[test]
fn dials() {
    let real = |script: &[u8]| sim::run_seeded(1, run(script));
    with_stack(|| check("dial", make, real, translated::dial));
}
