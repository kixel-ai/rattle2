//! The steps of `rattle/moq_relay/src/givers.rt` and `takers.rt`, with moq-relay's own `Handoff` and `Sockets` over Unix sockets.

use std::fmt::Write as _;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixDatagram;
use std::time::Duration;

use super::*;
use crate::parity::{Random, check};

/// Enough for a loaded machine. Nothing waits for as long unless the relay hangs.
const PATIENCE: Duration = Duration::from_secs(20);

fn run_tokio<T>(future: impl Future<Output = T>) -> T {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    runtime.expect("a runtime").block_on(async {
        tokio::time::timeout(PATIENCE, future)
            .await
            .expect("the relay hangs")
    })
}

fn entry(role: Role, fds: usize) -> Entry {
    Entry {
        role,
        addr: None,
        path: None,
        group: None,
        fds,
    }
}

struct Old {
    running: tokio::task::JoinHandle<()>,
    handed: tokio::sync::watch::Receiver<bool>,
    alone: tokio::sync::oneshot::Receiver<()>,
    predecessor: Option<UnixStream>,
    path: PathBuf,
    _cluster: Cluster,
    observer: crate::shutdown::Observer,
}

impl Old {
    /// A relay with these many sockets, which are copies of one.
    fn new(
        folder: &Path,
        sockets: usize,
        beside: bool,
        left: Option<tokio::signal::unix::Signal>,
        window: Duration,
    ) -> Old {
        let path = folder.join("control");
        let socket = UnixDatagram::unbound().expect("a socket");
        let copies = (0..sockets).map(|_| socket.as_fd().try_clone_to_owned().expect("a copy"));
        let (mine, predecessor) = UnixStream::pair().expect("a pair");
        let handoff = Handoff {
            control: bind_unix(&path).expect("a listener"),
            exports: vec![(entry(Role::Quic, sockets), copies.collect())],
            steering: None,
            predecessor: beside.then_some(Predecessor {
                stream: mine,
                link: None,
            }),
            links: JoinSet::new(),
        };
        handoff.control.set_nonblocking(true).expect("a listener");
        let cluster = Cluster::spawn(Default::default()).expect("a cluster");
        let (handed, has_handed) = tokio::sync::watch::channel(false);
        let (alone, is_alone) = tokio::sync::oneshot::channel();
        let (drain, observer) = crate::shutdown::Observer::new(PATIENCE);
        let events = Events {
            cluster: cluster.clone(),
            handed,
            alone: Some(alone),
            drain,
            left,
            window,
        };
        Old {
            running: tokio::spawn(crate::task::boxed(async move {
                let _ = handoff.run(events).await;
            })),
            handed: has_handed,
            alone: is_alone,
            predecessor: beside.then_some(predecessor),
            path,
            _cluster: cluster,
            observer,
        }
    }

    /// Connects, and gives what came with the socket: how many descriptors in how many messages.
    async fn connect(&self) -> Result<(UnixStream, usize, usize), String> {
        let stream = UnixStream::connect(&self.path).await.expect("a relay");
        let mut data = Vec::new();
        let mut fds = Vec::new();
        loop {
            assert!(
                recv(&stream, &mut data, &mut fds).await.expect("a relay") > 0,
                "it closed the connection"
            );
            let Some(len) = data.first_chunk::<4>() else {
                continue;
            };
            let end = 4 + u32::from_be_bytes(*len) as usize;
            if data.len() < end {
                continue;
            }
            let hello: Hello = serde_json::from_slice(&data[4..end]).expect("a hello");
            if let Some(refused) = hello.refused {
                return Err(refused);
            }
            if data.last() == Some(&LINK) && hello.link {
                let batches = data[end..].iter().filter(|it| **it == BATCH).count();
                // The last one is the link's.
                return Ok((stream, fds.len() - 1, batches));
            }
        }
    }
}

async fn run_giver(script: &[u8]) -> String {
    let mut out = String::new();
    let Some((first, steps)) = script.split_first() else {
        return out;
    };
    let count = [0, 1, 2, 5, 253, 254][usize::from(first % 6)];
    let folder = tempfile::tempdir().expect("a folder");
    let mut old = Old::new(folder.path(), count, *first >= 128, None, PATIENCE);
    let mut successor: Option<UnixStream> = None;
    let mut has_served = false;
    for byte in steps {
        let is_offered = successor.is_some() && !has_served;
        let act = match byte % 8 {
            0 if successor.is_none() => match old.connect().await {
                Ok((stream, sockets, batches)) => {
                    successor = Some(stream);
                    has_served = false;
                    format!("offer {sockets} in {batches}")
                }
                Err(_) => "refuse".to_string(),
            },
            1 if is_offered => {
                let stream = successor.as_ref().expect("offered");
                // A relay that retired before is told so again.
                old.handed.mark_unchanged();
                send(stream, &[TOOK], &[]).await.expect("sent");
                old.handed.changed().await.expect("a relay");
                has_served = true;
                "retire".to_string()
            }
            2 if is_offered => {
                let answer: &[u8] =
                    [&[70][..], &[TOOK, TOOK], &[70, TOOK]][usize::from(byte / 8 % 3)];
                let stream = successor.take().expect("offered");
                send(&stream, answer, &[]).await.expect("sent");
                closed(Some(&stream)).await;
                "take-back".to_string()
            }
            // That the old relay takes over again shows when the next one can connect.
            3 if successor.take().is_some() => "take-back".to_string(),
            4 if old.predecessor.take().is_some() => {
                let _ = (&mut old.alone).await;
                "take-back".to_string()
            }
            _ => "nothing".to_string(),
        };
        let state = if *old.handed.borrow() {
            "retired"
        } else {
            "accepts"
        };
        writeln!(out, "{act} {state} ").expect("a string");
    }
    assert!(!old.running.is_finished());
    write!(out, "closes {count} ").expect("a string");
    old.running.abort();
    out
}

#[test]
fn givers() {
    let make = |random: &mut Random| {
        let count = 1 + random.below(12);
        // Many sockets take long, so they are rare.
        let first = random.pick(&[0, 1, 1, 2, 2, 3, 3, 3]) + 128 * u8::from(random.below(4) == 0);
        let first = if random.below(20) == 0 {
            4 + random.below(2) as u8
        } else {
            first
        };
        let first = if first >= 128 { 132 + first % 6 } else { first };
        std::iter::once(first)
            .chain(
                (0..count)
                    .map(|_| random.pick(&[0, 0, 0, 1, 1, 2, 3, 4]) + 8 * random.below(3) as u8),
            )
            .collect()
    };
    check(
        "giver",
        make,
        |script| run_tokio(run_giver(script)),
        translated::giver,
    );
}

/// The place that `takers.rt` means by this byte, which is an address or a path.
fn place(byte: u8) -> (Option<SocketAddr>, Option<PathBuf>) {
    let v4 = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let v6 = IpAddr::V6(Ipv6Addr::LOCALHOST);
    let address = |ip, port| (Some(SocketAddr::new(ip, port)), None);
    match byte % 8 {
        0 => address(v4, 4443),
        1 => address(v4, 443),
        2 => address(v4, 0),
        3 => address(v6, 4443),
        4 => address(IpAddr::V6(Ipv6Addr::from_bits(0x7f000001)), 4443),
        5 => address(v6, 0),
        6 => (None, Some("/a".into())),
        _ => (None, Some("/b".into())),
    }
}

fn role(byte: u8) -> Role {
    [
        Role::Quic,
        Role::Tcp,
        Role::Unix,
        Role::WebHttp,
        Role::WebHttps,
        Role::Internal,
        Role::Control,
        Role::Control,
    ][usize::from(byte % 8)]
}

/// Which file it is, on any copy.
fn inode(fd: &OwnedFd) -> u64 {
    let file = std::fs::File::from(fd.try_clone().expect("a copy"));
    file.metadata().expect("a file").ino()
}

async fn run_taker(script: &[u8]) -> String {
    let mut out = String::new();
    let byte = |at: usize| script.get(at).copied().unwrap_or(0);
    let count = usize::from(byte(0) % 4);
    let mut hello = Hello {
        version: VERSION,
        link: byte(0) >= 128,
        ..Default::default()
    };
    for at in 0..count {
        let it = byte(2 * at + 1);
        let (addr, path) = place(byte(2 * at + 2));
        hello.sockets.push(Entry {
            addr,
            path,
            ..entry(role(it), usize::from(it / 8 % 8))
        });
    }
    let announced: usize = hello.sockets.iter().map(|it| it.fds).sum();
    write!(out, "batches {} ", announced.div_ceil(5)).expect("a string");

    let arriving = usize::from(byte(2 * count + 1));
    let files: Vec<_> = (0..arriving)
        .map(|_| UnixDatagram::unbound().expect("a socket"))
        .collect();
    let inodes: Vec<_> = files
        .iter()
        .map(|it| inode(&it.as_fd().try_clone_to_owned().expect("a copy")))
        .collect();
    let number = |fd: &OwnedFd| {
        inodes
            .iter()
            .position(|it| *it == inode(fd))
            .expect("one of ours")
    };
    let (old, new) = UnixStream::pair().expect("a pair");
    let fds: Vec<_> = files.iter().map(|it| it.as_fd()).collect();
    // All ride on the hello, and as many bytes follow as the new relay waits for.
    let mut message = frame(&serde_json::to_vec(&hello).expect("a hello"));
    message.extend(std::iter::repeat_n(
        BATCH,
        announced.div_ceil(kuic_sock::fd::MAX),
    ));
    message.extend(hello.link.then_some(LINK));
    send(&old, &message, &fds).await.expect("sent");
    drop(old);
    let Ok((hello, fds, link)) = receive(&new).await else {
        write!(out, "refused {arriving} ").expect("a string");
        return out;
    };
    match link {
        Some(link) => write!(out, "link {} ", number(&link)).expect("a string"),
        None => out.push_str("alone "),
    }
    out.push('\n');
    // As `Sockets::open` does.
    let mut sockets = Sockets::disabled();
    let mut fds = fds.into_iter();
    for entry in hello.sockets {
        let taken = fds.by_ref().take(entry.fds).collect();
        sockets.inherited.insert(entry.role, (entry, taken));
    }
    let asked = 2 * count + 2;
    for pair in 0..script.len().saturating_sub(asked) / 2 {
        let role = role(byte(asked + 2 * pair));
        let numbers = |fds: &[OwnedFd]| {
            fds.iter()
                .map(|it| format!("{} ", number(it)))
                .collect::<String>()
        };
        let there = sockets.inherited.get(&role).map(|(_, fds)| numbers(fds));
        // As `Sockets::tcp` and `Sockets::unix` ask.
        let taken = match place(byte(asked + 2 * pair + 1)) {
            (Some(addr), _) => sockets.take(role, |entry| {
                entry.addr.is_some_and(|held| serves(held, addr))
            }),
            (None, path) => sockets.take(role, |entry| entry.path == path),
        };
        match (taken, there) {
            (Some((_, fds)), _) => writeln!(out, "adopt {}", numbers(&fds)),
            (None, Some(there)) => writeln!(out, "rebind {there}"),
            (None, None) => writeln!(out, "bind "),
        }
        .expect("a string");
    }
    write!(out, "left {} ", sockets.inherited.len()).expect("a string");
    out
}

#[test]
fn takers() {
    let make = |random: &mut Random| {
        let count = random.below(4);
        let has_link = random.below(2);
        let mut script = vec![(count + 4 * random.below(8) + 128 * has_link) as u8];
        // No role is there twice, as no relay has two listeners for one.
        let first = random.below(7);
        let mut announced = 0;
        for at in 0..count {
            let sockets = random.pick(&[0, 1, 1, 1, 2, 7]);
            announced += u64::from(sockets);
            script.push(((first + at) % 7) as u8 + 8 * sockets);
            script.push(random.below(8) as u8);
        }
        let more = [has_link, has_link, 0, 1, 2][random.below(5) as usize];
        let arriving = if random.below(6) == 0 {
            random.below(20)
        } else {
            announced + more
        };
        script.push(arriving as u8);
        for _ in 0..random.below(6) {
            // Half of them ask for a listener where it is.
            let at = random.below(4);
            let same = script
                .get(2 * at as usize + 2)
                .copied()
                .filter(|_| at < count && random.below(2) == 0);
            script.push(((first + at) % 7) as u8);
            script.push(same.unwrap_or(random.below(8) as u8));
        }
        script
    };
    check(
        "taker",
        make,
        |script| run_tokio(run_taker(script)),
        translated::taker,
    );
}

/// moq-relay waits for a successor's answer and for nothing else, so one that hangs keeps it from draining after its stand-in left. Ours
/// gives that successor up after some time, and drains then.
#[test]
fn a_successor_that_hangs() {
    use tokio::signal::unix::{SignalKind, signal};
    run_tokio(async {
        for hangs in [false, true] {
            let folder = tempfile::tempdir().expect("a folder");
            let left = signal(SignalKind::user_defined2()).expect("a handler");
            let old = Old::new(
                folder.path(),
                1,
                false,
                Some(left),
                Duration::from_millis(50),
            );
            let successor = match hangs {
                true => Some(old.connect().await.expect("an offer")),
                false => None,
            };
            // SAFETY: it has no preconditions, and `left` handles the signal.
            assert_eq!(unsafe { libc::raise(libc::SIGUSR2) }, 0);
            tokio::time::sleep(Duration::from_secs(1)).await;
            assert_eq!(old.observer.deadline().is_some(), !hangs);
            // It drains only after the successor is gone.
            drop(successor);
            tokio::time::sleep(Duration::from_secs(1)).await;
            assert!(old.observer.deadline().is_some());
            old.running.abort();
        }
    });
    let ours = translated::giver(&[1, 0, 5, 54]);
    let ours = std::str::from_utf8(ours.bytes()).expect("text");
    assert!(ours.contains("\ntake-back drain accepts"), "{ours}");
}
