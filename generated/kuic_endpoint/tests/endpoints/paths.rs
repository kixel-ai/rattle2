//! Connections with several paths (RFC 10069), whose datagrams the endpoints tell apart by their IDs.

use kuic_endpoint::{Connection, Endpoint, Ids, Lost, Open, PathState, Refused};

use crate::net::{CLIENT, Net, SECOND, SERVER, client, is_empty, keyed, place, server};
use crate::{close_all, dial, host, lost};

/// Where the client's other sockets are.
const SOCKETS: [u8; 3] = [10, 11, 12];

/// Two ends that take so many paths, with a connection.
fn connected(client_paths: u8, server_paths: u8) -> (Net<2>, u64) {
    let (mut client, mut server) = (client(keyed()), server(keyed()));
    client.max_paths = Some(client_paths);
    server.max_paths = Some(server_paths);
    let mut net = Net::new([host(CLIENT, &client, 1), host(SERVER, &server, 2)]);
    net.hosts[0].sockets = SOCKETS.map(place).to_vec();
    let id = dial(&mut net, vec![]);
    net.run(SECOND);
    (net, id)
}

/// The client opens a path from this socket.
pub fn open<const N: usize>(net: &mut Net<N>, id: u64, socket: u32) -> u32 {
    let now = net.now;
    let link = net.hosts[0].links.get_mut(&id).expect("a link");
    let open = Open {
        socket: Some(socket),
        remote: SERVER,
        is_backup: false,
    };
    let path = link.conn.open_path(now, open).expect("a path");
    net.hosts[0].follow(now, id);
    net.run(SECOND);
    let is_live = |it: &Connection| it.path_state(path) == Some(PathState::Live);
    assert!(is_live(&net.hosts[0].links[&id].conn));
    // Other connections, which have no such path, may be there.
    let there = net.hosts[1].links.values().filter(|it| is_live(&it.conn));
    assert_eq!(there.count(), 1);
    path
}

fn abandon(net: &mut Net<2>, id: u64, path: u32) {
    let now = net.now;
    let link = net.hosts[0].links.get_mut(&id).expect("a link");
    assert!(link.conn.abandon_path(now, path).is_ok());
    net.hosts[0].follow(now, id);
}

fn all<const N: usize>(net: &Net<N>) -> impl Iterator<Item = &Connection> {
    let links = net.hosts.iter().flat_map(|it| it.links.values());
    links.map(|it| &it.conn)
}

/// Both ends of the only connection say something, which has to arrive.
fn talk(net: &mut Net<2>) {
    let len = if cfg!(miri) { 2000 } else { 50_000 };
    let count = |net: &Net<2>| {
        net.hosts
            .each_ref()
            .map(|it| it.links.values().map(|it| it.heard().len()).sum())
    };
    let before: [usize; 2] = count(net);
    for host in &mut net.hosts {
        for link in host.links.values_mut() {
            link.say(vec![5; len]);
        }
    }
    net.run(20 * SECOND);
    assert_eq!(count(net), before.map(|it| it + 1));
}

fn paths(net: &Net<2>) -> [usize; 2] {
    net.hosts.each_ref().map(|it| it.endpoint.sizes().paths)
}

/// Each path leaves by its own socket, and one that dies or is abandoned hands on to another.
#[test]
fn a_connection_moves_between_its_paths() {
    let (mut net, id) = connected(3, 3);
    talk(&mut net);
    assert_eq!(open(&mut net, id, 0), 1);
    talk(&mut net);
    // Nothing goes by the first socket any more.
    net.dead = vec![CLIENT];
    talk(&mut net);
    if cfg!(miri) {
        // What follows takes Miri many minutes.
        return;
    }
    net.dead.clear();
    abandon(&mut net, id, 0);
    talk(&mut net);
    // A number isn't used again.
    assert_eq!(open(&mut net, id, 1), 2);
    abandon(&mut net, id, 1);
    net.dead = vec![CLIENT, place(SOCKETS[0])];
    talk(&mut net);
    assert!(all(&net).all(|it| it.paths() == [2]));
    close_all(&mut net);
}

/// All that leads to a path goes with it, however many come and go.
#[test]
fn a_path_that_is_gone_leaves_nothing() {
    let (mut net, id) = connected(2, 2);
    let mut path = open(&mut net, id, 0);
    abandon(&mut net, id, 0);
    net.run(20 * SECOND);
    let (before, names) = (
        paths(&net),
        net.hosts.each_ref().map(|it| it.endpoint.sizes().names),
    );
    for turn in 1..=if cfg!(miri) { 1 } else { 10 } {
        let next = open(&mut net, id, turn % 2);
        abandon(&mut net, id, path);
        net.run(20 * SECOND);
        path = next;
        assert_eq!(paths(&net), before);
        assert_eq!(
            net.hosts.each_ref().map(|it| it.endpoint.sizes().names),
            names
        );
    }
    talk(&mut net);
    close_all(&mut net);
}

/// A path has 32 names at most, and not a connection.
#[test]
fn each_path_has_ids_of_its_own() {
    let (mut net, id) = connected(40, 40);
    let sizes = net.hosts[1].endpoint.sizes();
    assert_eq!((sizes.connections, sizes.paths), (1, 39));
    assert!(sizes.names > 32, "{} names", sizes.names);
    assert_eq!(open(&mut net, id, 0), 1);
    talk(&mut net);
    close_all(&mut net);
}

/// A server that restarts resets a connection that has only another path left.
#[test]
fn a_restarted_server_resets_a_path() {
    let (mut net, id) = connected(2, 2);
    open(&mut net, id, 0);
    abandon(&mut net, id, 0);
    net.run(20 * SECOND);
    let mut settings = server(keyed());
    settings.max_paths = Some(2);
    net.hosts[1] = host(SERVER, &settings, 3);
    let link = net.hosts[0].links.get_mut(&id).expect("a link");
    link.say(vec![1; 100]);
    net.run(SECOND);
    assert!(matches!(lost(&mut net, id), Some(Lost::Reset)));
    net.run(20 * SECOND);
    assert!(net.hosts.iter().all(|it| is_empty(&it.endpoint)));
}

/// Only an ID says which path a datagram is for.
#[test]
fn several_paths_need_ids() {
    let empty = Ids::Random {
        len: 0,
        shard: None,
    };
    for (ids, most) in [(empty, 2), (keyed(), 0)] {
        let mut settings = client(ids);
        settings.max_paths = Some(most);
        assert!(matches!(
            Endpoint::insecure(&settings, 1),
            Err(Refused::MaxPaths)
        ));
    }
    // A server that takes several is told of a client without one, and gives it one path.
    let mut settings = server(keyed());
    settings.max_paths = Some(2);
    let mut net = Net::new([host(CLIENT, &client(empty), 1), host(SERVER, &settings, 2)]);
    dial(&mut net, vec![]);
    net.run(SECOND);
    assert!(all(&net).all(|it| it.is_confirmed() && it.path_frames().is_none()));
    talk(&mut net);
    close_all(&mut net);
}
