//! Endpoints whose connections talk to each other: that each datagram gets where it belongs, that no stranger fills the tables, and that it
//! all works with a real TLS.

mod net;
#[cfg(all(not(miri), target_pointer_width = "64"))]
#[path = "../../../kuic_tls.rs"]
mod session;
#[cfg(all(not(miri), target_pointer_width = "64"))]
mod tls;

use kuic_endpoint::{
    Begun, Config, Connection, Endpoint, Ids, Invalid, Lost, NoAccept, NoDial, Settings, Shard,
    Toys, VarInt, issue_insecure, parameters,
};
use net::{CLIENT, Datagram, Host, Net, Policy, SECOND, SERVER, WALL, client, is_empty, keyed};
use net::{place, server};

fn toys(begun: Begun, config: &Config) -> Result<Connection, Invalid> {
    let toys = Toys {
        says: parameters(config, &begun.says)?,
        seed: begun.id,
        seals: 1 << 20,
        failures: 1000,
    };
    Connection::insecure(begun.start, config, toys)
}

fn host(at: kuic_endpoint::Address, settings: &Settings, seed: u64) -> Host {
    let Ok(endpoint) = Endpoint::insecure(settings, seed) else {
        panic!("valid settings");
    };
    Host::new(at, endpoint, Box::new(toys))
}

fn pair(client_ids: Ids, server_ids: Ids) -> Net<2> {
    Net::new([
        host(CLIENT, &client(client_ids), 1),
        host(SERVER, &server(server_ids), 2),
    ])
}

fn dial(net: &mut Net<2>, token: Vec<u8>) -> u64 {
    let id = net.hosts[0].dial(net.now, SERVER, token);
    id.expect("a connection")
}

/// Why a client's connection ended.
fn lost(net: &mut Net<2>, id: u64) -> Option<Lost> {
    net.hosts[0]
        .links
        .get_mut(&id)
        .expect("its link")
        .conn
        .lost()
}

fn close_all(net: &mut Net<2>) {
    let now = net.now;
    for link in net.hosts[0].links.values_mut() {
        link.conn.close(now, VarInt::from_u32(7), Vec::new());
    }
    net.run(60 * SECOND);
    assert!(net.hosts.iter().all(|it| is_empty(&it.endpoint)));
}

/// Several connections of the same two endpoints, each with streams of its own both ways.
fn talks(client_ids: Ids, server_ids: Ids, connections: u8) {
    let mut net = pair(client_ids, server_ids);
    let ids: Vec<u64> = (0..connections).map(|_| dial(&mut net, vec![])).collect();
    net.run(SECOND);
    let len = if cfg!(miri) { 2000 } else { 50_000 };
    for (number, id) in ids.iter().enumerate() {
        let link = net.hosts[0].links.get_mut(id).expect("a link");
        assert!(link.conn.is_confirmed());
        link.say(vec![number as u8; len]);
    }
    assert_eq!(net.hosts[1].links.len(), usize::from(connections));
    net.run(5 * SECOND);
    let mut heard = Vec::new();
    for link in net.hosts[1].links.values_mut() {
        let all = link.heard();
        assert_eq!(all.len(), 1);
        assert!(all[0].len() == len && all[0].iter().all(|it| *it == all[0][0]));
        let first = all[0][0];
        heard.push(first);
        link.say(vec![first + 100; len]);
    }
    heard.sort();
    assert_eq!(heard, (0..connections).collect::<Vec<_>>());
    net.run(5 * SECOND);
    for (number, id) in ids.iter().enumerate() {
        let all = net.hosts[0].links[id].heard();
        assert!(all == [vec![number as u8 + 100; len]]);
    }
    let sizes = net.hosts[1].endpoint.sizes();
    assert_eq!(sizes.connections, usize::from(connections));
    assert_eq!((sizes.attempts, sizes.buffered), (0, 0));
    close_all(&mut net);
}

#[test]
fn connections_share_an_endpoint() {
    talks(keyed(), keyed(), 3);
}

#[test]
fn a_shard_names_its_ids() {
    let shard = Shard {
        index: 3,
        count: 8,
        generations: 2,
    };
    let ids = Ids::Random {
        len: 8,
        shard: Some(shard),
    };
    talks(
        Ids::Random {
            len: 20,
            shard: None,
        },
        ids,
        2,
    );
    let Ok(mut endpoint) = Endpoint::insecure(&client(ids), 1) else {
        panic!("valid settings");
    };
    let mut firsts: Vec<u8> = Vec::new();
    for _ in 0..200 {
        let begun = endpoint.dial(SERVER, 0);
        firsts.push(begun.expect("a connection").start.ours[0]);
    }
    assert!(firsts.iter().all(|it| it % 8 == 3));
    // The other bits are random.
    firsts.sort();
    firsts.dedup();
    assert!(firsts.len() > 16);
}

/// Then an address has one connection.
#[test]
fn ids_may_be_empty() {
    let empty = Ids::Random {
        len: 0,
        shard: None,
    };
    talks(empty, keyed(), 1);
    talks(keyed(), empty, 1);
    talks(empty, empty, 1);
}

/// What `kuic` does otherwise: there the end of the first takes the second's route along, and its datagrams go nowhere.
#[test]
fn a_late_end_leaves_the_next_connection_of_an_address() {
    let empty = Ids::Random {
        len: 0,
        shard: None,
    };
    let mut net = pair(empty, keyed());
    let first = dial(&mut net, vec![]);
    net.run(SECOND);
    let second = dial(&mut net, vec![]);
    net.run(SECOND / 100);
    assert!(net.hosts[0].endpoint.end(first));
    net.hosts[0].links.remove(&first);
    net.run(SECOND);
    assert!(net.hosts[0].links[&second].conn.is_confirmed());
}

#[test]
fn a_retry_validates_the_address() {
    let mut net = pair(keyed(), keyed());
    net.hosts[1].policy = Policy::Retry;
    let id = dial(&mut net, vec![]);
    net.run(SECOND);
    assert!(net.hosts[0].links[&id].conn.is_confirmed());
    assert!(net.hosts[1].links.values().all(|it| it.is_validated));
    close_all(&mut net);
}

#[test]
fn a_refused_client_hears_so() {
    let mut net = pair(keyed(), keyed());
    net.hosts[1].policy = Policy::Refuse;
    let id = dial(&mut net, vec![]);
    net.run(SECOND);
    assert!(is_empty(&net.hosts[1].endpoint));
    // CONNECTION_REFUSED
    assert!(matches!(lost(&mut net, id), Some(Lost::PeerFault(code, ..)) if code.get() == 2));
}

/// An attempt that can't become a connection is over, and its client hears why.
#[test]
fn a_failed_attempt_is_over() {
    // The server's own settings are wrong. The client's hello takes two datagrams, each of which is an attempt.
    let mut net = pair(keyed(), keyed());
    net.hosts[1].config.limits.send_window = Some(0);
    let refused = dial(&mut net, vec![]);
    net.run(SECOND);
    assert!(net.hosts[1].failed > 0);
    assert!(is_empty(&net.hosts[1].endpoint));
    // CONNECTION_REFUSED
    assert!(matches!(lost(&mut net, refused), Some(Lost::PeerFault(code, ..)) if code.get() == 2));

    // The client says that it has another ID.
    let client = Endpoint::insecure(&client(keyed()), 1);
    let client = client.unwrap_or_else(|_| panic!("valid settings"));
    let liar = |mut begun: Begun, config: &Config| {
        begun.says.ours = vec![1; 8];
        toys(begun, config)
    };
    let client = Host::new(CLIENT, client, Box::new(liar));
    // All of its hello is in the first datagram.
    let mut settings = server(keyed());
    settings.max_udp_payload = 1600;
    let mut net = Net::new([client, host(SERVER, &settings, 2)]);
    net.hosts[0].config.initial_mtu = 1600;
    let failed = dial(&mut net, vec![]);
    net.run(SECOND);
    assert!(net.hosts[1].failed > 0);
    assert!(is_empty(&net.hosts[1].endpoint));
    // TRANSPORT_PARAMETER_ERROR
    assert!(matches!(lost(&mut net, failed), Some(Lost::PeerFault(code, ..)) if code.get() == 8));
}

/// A dial whose connection can't start leaves nothing behind.
#[test]
fn a_failed_dial_is_over() {
    let host = &mut pair(keyed(), keyed()).hosts[0];
    host.config.limits.send_window = Some(0);
    let begun = host.endpoint.dial(SERVER, 0).expect("a connection");
    let id = begun.id;
    let made = toys(begun, &host.config);
    assert!(host.endpoint.dialed(id, made).is_err());
    assert!(is_empty(&host.endpoint));
}

/// The endpoint tells its connections apart by the IDs of path 0 alone, so it takes none that may open others.
#[test]
fn several_paths_are_refused() {
    let host = &mut pair(keyed(), keyed()).hosts[0];
    host.config.max_paths = Some(2);
    let begun = host.endpoint.dial(SERVER, 0).expect("a connection");
    let id = begun.id;
    let made = toys(begun, &host.config);
    assert!(made.is_ok());
    assert!(matches!(
        host.endpoint.dialed(id, made),
        Err(Invalid::Paths)
    ));
    assert!(is_empty(&host.endpoint));
}

/// A server that restarts with the same keys tells the clients of the one before that it knows nothing of them.
#[test]
fn a_restarted_server_resets() {
    let mut net = pair(keyed(), keyed());
    let id = dial(&mut net, vec![]);
    net.run(SECOND);
    net.hosts[1] = host(SERVER, &server(keyed()), 3);
    let link = net.hosts[0].links.get_mut(&id).expect("a link");
    link.say(vec![1; 100]);
    net.run(SECOND);
    assert!(matches!(lost(&mut net, id), Some(Lost::Reset)));
    net.run(20 * SECOND);
    assert!(net.hosts.iter().all(|it| is_empty(&it.endpoint)));
}

/// Whether the server took the client's address for its own with this token.
fn is_validated(net: &mut Net<2>, token: &[u8]) -> bool {
    let known: Vec<u64> = net.hosts[1].links.keys().copied().collect();
    dial(net, token.to_vec());
    net.run(SECOND);
    let new = net.hosts[1].links.iter().find(|it| !known.contains(it.0));
    new.expect("another connection").1.is_validated
}

#[test]
fn a_token_validates_once() {
    let mut net = pair(keyed(), keyed());
    let wall = WALL + net.now;
    let token = issue_insecure(CLIENT.ip, wall, 1);
    assert!(is_validated(&mut net, &token));
    // Again, one for another address, one that is too old, and one that nobody made.
    assert!(!is_validated(&mut net, &token));
    if cfg!(miri) {
        return;
    }
    assert!(!is_validated(&mut net, &issue_insecure(SERVER.ip, wall, 2)));
    let old = wall - 15 * 86_400 * SECOND;
    assert!(!is_validated(&mut net, &issue_insecure(CLIENT.ip, old, 3)));
    assert!(!is_validated(&mut net, &[9; 50]));
    assert!(is_validated(&mut net, &issue_insecure(CLIENT.ip, wall, 4)));
}

/// What comes while an attempt waits is kept for it, up to its limit, and in order.
#[test]
fn an_attempt_keeps_what_comes() {
    let mut settings = server(keyed());
    let limits = settings.server.as_mut().expect("a server");
    limits.max_attempts = 3;
    limits.attempt_buffer = 5000;
    let mut net = Net::new([
        host(CLIENT, &client(keyed()), 1),
        host(SERVER, &settings, 2),
    ]);
    net.hosts[1].policy = Policy::Hold;
    // Miri would take minutes for more.
    let count = if cfg!(miri) { 5 } else { 10 };
    let ids: Vec<u64> = (0..count).map(|_| dial(&mut net, vec![])).collect();
    net.run(5 * SECOND);
    // The others found no room, however often they asked.
    let sizes = net.hosts[1].endpoint.sizes();
    assert_eq!((sizes.attempts, sizes.connections), (3, 0));
    assert!(sizes.buffered > 3 * 2 * 1200 && sizes.buffered <= 3 * 5000);
    let held = std::mem::take(&mut net.hosts[1].held);
    assert_eq!(held.len(), 3);
    net.hosts[1].policy = Policy::Accept;
    let now = net.now;
    for id in held {
        net.hosts[1].accept(now, id);
        assert_eq!(net.hosts[1].endpoint.confirm(id).map(|it| it.len()), None);
    }
    net.run(9 * SECOND);
    let host = &net.hosts[0];
    assert!(ids.iter().all(|id| host.links[id].conn.is_confirmed()));
    close_all(&mut net);
}

#[test]
fn an_old_attempt_is_gone() {
    let mut net = pair(keyed(), keyed());
    net.hosts[1].policy = Policy::Hold;
    dial(&mut net, vec![]);
    net.run(SECOND);
    let id = net.hosts[1].held[0];
    let (now, endpoint) = (net.now + 10 * SECOND, &mut net.hosts[1].endpoint);
    let mut out = Vec::new();
    assert!(matches!(
        endpoint.accept(id, now, &mut out),
        Err(NoAccept::TimedOut)
    ));
    assert!(matches!(
        endpoint.accept(id, now, &mut out),
        Err(NoAccept::Unknown)
    ));
    assert!(out.is_empty() && is_empty(endpoint));
}

/// 256 IDs last for so many connections and no more, and come back.
#[test]
fn ids_run_out() {
    let ids = Ids::Random {
        len: 1,
        shard: None,
    };
    let mut it = host(CLIENT, &client(ids), 1).endpoint;
    let mut all = Vec::new();
    let why = loop {
        match it.dial(SERVER, 0) {
            Ok(begun) => all.push(begun),
            Err(why) => break why,
        }
    };
    assert_eq!(why, NoDial::NoIds);
    assert_eq!(all.len(), 193);
    let mut names: Vec<_> = all.iter().map(|it| &it.start.ours).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), all.len());
    assert!(all.iter().all(|begun| it.end(begun.id)));
    assert!(it.dial(SERVER, 0).is_ok());
}

/// Bytes that nobody made lead nowhere, and get at most fewer back.
#[test]
fn noise_changes_nothing() {
    let mut net = pair(keyed(), keyed());
    let id = dial(&mut net, vec![]);
    net.run(SECOND);
    let before = net.hosts[1].endpoint.sizes();
    let mut word = 1_u64;
    for _ in 0..if cfg!(miri) { 50 } else { 20_000 } {
        let mut bytes = Vec::new();
        for _ in 0..word % 200 {
            word = word.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(1);
            bytes.extend((word >> 32).to_le_bytes());
        }
        word = word.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(1);
        let from = place(3 + (word % 100) as u8);
        let noise = Datagram {
            from,
            to: SERVER,
            bytes,
        };
        net.flights.push((net.now, noise));
    }
    net.run(SECOND);
    assert_eq!(net.hosts[1].endpoint.sizes(), before);
    let link = net.hosts[0].links.get_mut(&id).expect("a link");
    link.say(vec![1; 100]);
    net.run(SECOND);
    let link = net.hosts[1].links.values().next().expect("a link");
    assert!(link.heard() == [[1; 100]]);
}
