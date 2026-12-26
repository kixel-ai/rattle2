//! Two connections with TLS 1.3 by `rustls` on `rind`, as `stand_ins::provider` takes it from any TLS.

use std::sync::Arc;

use kuic_connection::{Connection, Invalid, Lost, Open, VarInt, defaults};
use stand_ins::provider;

use crate::net::{Datagram, End, LATENCY, MILLI, SERVER_AT, START, Setup, start};
use crate::session::{configs, session, source};

/// Both ends of a connection.
fn ends(trusts: bool) -> [End; 2] {
    try_ends(trusts, None, false).map(|it| it.unwrap_or_else(|_| panic!("valid settings")))
}

fn try_ends(trusts: bool, max_paths: Option<u8>, multipath: bool) -> [Result<End, Invalid>; 2] {
    let provider = Arc::new(rind_rustls::default_provider());
    let (client, server) = configs(&provider, trusts);
    let mut setup = Setup::new();
    setup.config = defaults();
    setup.config.max_paths = max_paths;
    [false, true].map(|is_server| {
        let (from, says) = start(START, is_server, &setup);
        let peers = if is_server { Err(&server) } else { Ok(&client) };
        let session = session(&provider, peers, says, multipath);
        let random = source(&provider);
        let tokens = provider::add_tokens(|_, _| None);
        let conn = Connection::new(from, &setup.config, session, random, tokens);
        conn.map(|it| End::new(it, is_server))
    })
}

/// They talk until that time, or both are over.
fn talk(ends: &mut [End; 2], now: &mut u64, until: u64) {
    let mut flights: Vec<(u64, usize, Datagram)> = Vec::new();
    loop {
        for (side, end) in ends.iter_mut().enumerate() {
            let all = end.send(*now);
            flights.extend(all.into_iter().map(|it| (*now + LATENCY, 1 - side, it)));
        }
        let timeouts = ends.iter().filter_map(|it| it.conn.next_timeout());
        let Some(due) = flights
            .iter()
            .map(|it| it.0)
            .chain(timeouts)
            .min()
            .filter(|it| *it <= until)
        else {
            *now = until;
            return;
        };
        *now = due.max(*now);
        for (_, to, datagram) in flights.extract_if(.., |it| it.0 <= due) {
            ends[to].receive(*now, &datagram);
        }
        for end in ends.iter_mut().filter(|it| it.is_due(due)) {
            end.handle_timeout(due);
        }
    }
}

/// One test, as it counts all entries of the table.
#[test]
fn a_real_tls_works() {
    let mut now = START;
    let mut pair = ends(true);
    talk(&mut pair, &mut now, START + 1000 * MILLI);
    assert!(pair.iter().all(|it| it.conn.is_confirmed()));

    // Each says something, and then again with the next keys. The first time it's more than a connection sends before it changes its keys
    // by itself, which is once, after up to 999 packets, so that this can't come right before one of the changes here.
    for round in 0..3 {
        let len = if round == 0 { 2_000_000 } else { 100_000 };
        for (side, end) in pair.iter_mut().enumerate() {
            end.say(vec![side as u8; len]);
        }
        now += MILLI;
        let until = now + 5000 * MILLI;
        talk(&mut pair, &mut now, until);
        for (side, end) in pair.iter().enumerate() {
            let (_, bytes, is_over) = &end.reads[round];
            assert!(*is_over && *bytes == vec![1 - side as u8; len]);
            let sent = end.conn.stats().expect("open").path.sent_packets;
            assert!(
                sent > 1100,
                "{sent} packets, so it may still change its keys by itself"
            );
        }
        // The peer has to acknowledge a packet with the keys of now before the next change (RFC 9001, section 6.1). An end that followed
        // the other's change may have sent only acknowledgments with them, which nobody acknowledges.
        pair[round % 2].conn.ping();
        let until = now + 1000 * MILLI;
        talk(&mut pair, &mut now, until);
        assert!(pair[round % 2].conn.update_keys());
    }

    pair[0]
        .conn
        .close(now, VarInt::from_u32(7), b"bye".to_vec());
    let until = now + 5000 * MILLI;
    talk(&mut pair, &mut now, until);
    assert!(pair.iter().all(|it| it.is_drained));
    assert!(
        matches!(pair[1].lost(), Some(Lost::PeerClosed(code, why)) if code.get() == 7 && why == b"bye")
    );
    // Nothing is left of the keys, the sessions and the sources of random numbers.
    drop(pair);
    assert_eq!(provider::entries(), 0);

    // With keys that take the path into the nonce, there may be another, which then has all alone.
    let mut pair = try_ends(true, Some(2), true).map(|it| it.unwrap_or_else(|_| panic!("valid")));
    let mut now = START;
    talk(&mut pair, &mut now, START + 1000 * MILLI);
    let open = Open {
        socket: Some(1),
        remote: SERVER_AT,
        is_backup: false,
    };
    assert_eq!(pair[0].conn.open_path(now, open), Ok(1));
    pair[0].follow(now);
    let until = now + 1000 * MILLI;
    talk(&mut pair, &mut now, until);
    assert!(pair[0].conn.abandon_path(now, 0).is_ok());
    for (side, end) in pair.iter_mut().enumerate() {
        end.say(vec![side as u8; 100_000]);
    }
    let until = now + 5000 * MILLI;
    talk(&mut pair, &mut now, until);
    for (side, end) in pair.iter().enumerate() {
        assert_eq!(end.conn.paths(), [1]);
        assert!(end.reads[0].2 && end.reads[0].1 == vec![1 - side as u8; 100_000]);
    }
    drop(pair);
    // With others both ends refuse, as packets of two paths would have the same nonces.
    for end in try_ends(true, Some(2), false) {
        assert!(matches!(end, Err(Invalid::Paths)));
    }
    assert_eq!(provider::entries(), 0);

    // A client that doesn't trust the server says why it ends.
    let mut pair = ends(false);
    let mut now = START;
    talk(&mut pair, &mut now, START + 5000 * MILLI);
    // CRYPTO_ERROR with TLS's `unknown_ca`.
    assert!(matches!(pair[0].lost(), Some(Lost::Fault(code, ..)) if code.get() == 0x130));
    assert!(matches!(pair[1].lost(), Some(Lost::PeerFault(code, ..)) if code.get() == 0x130));
    drop(pair);
    assert_eq!(provider::entries(), 0);
}
