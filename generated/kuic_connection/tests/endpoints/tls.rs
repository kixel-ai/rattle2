//! Two connections with TLS 1.3 by `rustls` on `rind`, as `stand_ins::provider` takes it from any TLS.

use std::sync::Arc;

use kuic_connection::{Connection, Lost, VarInt, defaults};
use stand_ins::provider;

use crate::net::{Datagram, End, LATENCY, MILLI, START, Setup, start};
use crate::session::{configs, session, source};

/// Both ends of a connection.
fn ends(trusts: bool) -> [End; 2] {
    let provider = Arc::new(rind_rustls::default_provider());
    let (client, server) = configs(&provider, trusts);
    let mut setup = Setup::new();
    setup.config = defaults();
    [false, true].map(|is_server| {
        let (from, says) = start(START, is_server, &setup);
        let peers = if is_server { Err(&server) } else { Ok(&client) };
        let session = session(&provider, peers, says);
        let random = source(&provider);
        let tokens = provider::add_tokens(|_, _| None);
        let conn = Connection::new(from, &setup.config, session, random, tokens);
        End::new(conn.unwrap_or_else(|_| panic!("valid settings")), is_server)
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

    // Each says something, and then again with the next keys.
    for round in 0..3 {
        for (side, end) in pair.iter_mut().enumerate() {
            end.say(vec![side as u8; 100_000]);
        }
        now += MILLI;
        let until = now + 5000 * MILLI;
        talk(&mut pair, &mut now, until);
        for (side, end) in pair.iter().enumerate() {
            let (_, bytes, is_over) = &end.reads[round];
            assert!(*is_over && *bytes == vec![1 - side as u8; 100_000]);
        }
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
