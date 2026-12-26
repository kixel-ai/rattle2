//! Two connections with several paths (RFC 10069).

use kuic_connection::{Change, Open, PathFail, PathState, Reason, VarInt};

use crate::net::{CLIENT_AT, FIRST, MILLI, Pair, SERVER_AT, Setup, forged, socket_at};
use crate::toy::{DATA, HANDSHAKE};

fn connected(client: u8, server: u8) -> Pair {
    Pair::connected(&Setup::several(client), &Setup::several(server))
}

fn open(socket: u32) -> Open {
    Open {
        socket: Some(socket),
        remote: SERVER_AT,
        is_backup: false,
    }
}

/// Both say something, which has to arrive.
fn talk(pair: &mut Pair) {
    let read = [&pair.client, &pair.server].map(|it| it.reads.len());
    pair.client.say(vec![1; 50_000]);
    pair.server.say(vec![2; 50_000]);
    pair.settle(pair.now + 10_000 * MILLI);
    for (end, read) in [&pair.client, &pair.server].into_iter().zip(read) {
        assert!(end.reads.len() == read + 1 && end.reads[read].2);
        assert_eq!(end.reads[read].1.len(), 50_000);
    }
}

#[test]
fn a_client_opens_a_path() {
    let mut pair = connected(2, 3);
    assert_eq!(pair.open_path(1), 1);
    for end in [&pair.client, &pair.server] {
        assert_eq!(end.conn.paths(), [0, 1]);
        assert!(end.conn.path_state(1) == Some(PathState::Live));
        let live = Change {
            path: 1,
            state: PathState::Live,
        };
        assert!(end.changes.last() == Some(&live));
    }
    let seen = pair.server.conn.path_stats(1).expect("a path").remote;
    assert_eq!(seen, socket_at(1));
    // The client takes no third.
    let refused = pair.client.conn.open_path(pair.now, open(2));
    assert_eq!(refused, Err(PathFail::Limit));
    let refused = pair.server.conn.open_path(pair.now, open(2));
    assert_eq!(refused, Err(PathFail::NotClient));
    talk(&mut pair);
}

#[test]
fn both_ends_have_to_allow_it() {
    for (client, server) in [
        (Setup::new(), Setup::several(2)),
        (Setup::several(2), Setup::new()),
    ] {
        let mut pair = Pair::connected(&client, &server);
        let refused = pair.client.conn.open_path(pair.now, open(1));
        assert_eq!(refused, Err(PathFail::NotNegotiated));
        talk(&mut pair);
        assert!(pair.client.conn.path_frames().is_none());
    }
}

#[test]
fn an_abandoned_path_is_gone_and_another_may_come() {
    let mut pair = connected(2, 2);
    pair.open_path(1);
    let now = pair.now;
    assert!(pair.client.conn.abandon_path(now, 0).is_ok());
    pair.client.follow(now);
    let last = pair.client.conn.abandon_path(now, 1);
    assert_eq!(last, Err(PathFail::Last));
    talk(&mut pair);
    for (end, reason) in [&pair.client, &pair.server].into_iter().zip([
        |it| it == Reason::Local,
        |it| matches!(it, Reason::Remote(_)),
    ]
        as [fn(Reason) -> bool; 2])
    {
        assert_eq!(end.conn.paths(), [1]);
        let mut changes = end.changes.iter().filter(|it| it.path == 0);
        assert!(changes.any(|it| matches!(it.state, PathState::Abandoned(why) if reason(why))));
    }
    // A number isn't used again.
    assert_eq!(pair.open_path(2), 2);
    talk(&mut pair);
}

#[test]
fn a_forged_packet_opens_no_path() {
    let mut pair = connected(2, 2);
    assert!(pair.client.conn.open_path(pair.now, open(1)).is_ok());
    pair.client.follow(pair.now);
    let all = pair.send(true);
    let first = all.iter().find(|it| it.from == socket_at(1)).expect("one");
    let mut forged = first.clone();
    *forged.bytes.last_mut().expect("bytes") ^= 1;
    pair.server.receive(pair.now, &forged);
    assert_eq!(pair.server.conn.paths(), [0]);
    assert!(pair.send(false).iter().all(|it| it.to == CLIENT_AT));
    pair.server.receive(pair.now, first);
    assert_eq!(pair.server.conn.paths(), [0, 1]);
}

/// Only path 0 ran the handshake, so that is where it ends, whichever path says that it did.
#[test]
fn a_handshake_ends_on_the_first_path() {
    for path in [0, 1] {
        let mut pair = Pair::new(&Setup::several(2), &Setup::several(2));
        for to_server in [true, false] {
            for it in pair.flight(to_server) {
                pair.give(to_server, it.bytes);
            }
        }
        // The server never gets the end of the handshake, which stays in flight.
        let last = pair.packets(true).concat();
        assert!(last.iter().any(|it| it.level == HANDSHAKE));
        assert!(!pair.client.conn.is_confirmed());
        assert_eq!(pair.client.conn.open_path(pair.now, open(1)), Ok(1));
        pair.client.follow(pair.now);
        // A HANDSHAKE_DONE.
        let mut done = forged(false, DATA, 200, &[0x1e]);
        if path == 1 {
            done.to = pair.client.id(path);
        }
        pair.give(false, done.seal(&FIRST));
        assert!(pair.client.conn.is_confirmed());
        // With the end of the handshake in flight, its timer would go off for packets that it has no keys for.
        let until = pair.now + 5000 * MILLI;
        pair.send(true);
        while let Some(at) = pair.client.conn.next_timeout().filter(|at| *at <= until) {
            pair.now = at.max(pair.now);
            pair.client.handle_timeout(at);
            assert!(!pair.send(true).is_empty());
        }
    }
}

#[test]
fn a_closed_connection_takes_no_ids() {
    let mut client = Setup::several(2);
    client.lifetime = Some(60_000 * MILLI);
    let mut pair = Pair::connected(&client, &Setup::several(2));
    let conn = &mut pair.client.conn;
    // It asks for IDs for the path after this one, which only come once it's closed.
    assert!(conn.open_path(pair.now, open(1)).is_ok());
    conn.close(pair.now, VarInt::from_u32(1), Vec::new());
    let end = conn.next_timeout().expect("a time");
    pair.client.follow(pair.now);
    assert_eq!(pair.client.conn.next_timeout(), Some(end));
    pair.client.handle_timeout(end);
    assert!(pair.client.is_drained);
    assert_eq!(pair.client.conn.next_timeout(), None);
}
