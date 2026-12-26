//! Two endpoints with TLS 1.3, tokens and stateless resets by `rustls` on `rind`, as a program would have them.

use kuic_endpoint::{Begun, Connection, Endpoint, Ip, Lost, VarInt, issue, parameters};
use rattle_native::{provider as crypto, tls};
use stand_ins::provider::{self, Keeper, Level};
use std::sync::{Arc, Mutex};

use crate::net::{CLIENT, Host, Net, Policy, SECOND, SERVER, WALL, client, keyed, place, server};
use crate::session::{level, session, source};

struct Keys {
    keeper: Mutex<crypto::Keeper>,
    now: u64,
}

impl Keeper for Keys {
    fn initial_keys(&self, dst_cid: &[u8]) -> Option<Level> {
        Some(level(tls::Level::initial(dst_cid, true)))
    }

    fn retry_tag(&self, dst_cid: &[u8], packet: &[u8]) -> [u8; 16] {
        let mut tag = [0; 16];
        assert!(crypto::retry_tag(dst_cid, packet, &mut tag));
        tag
    }

    fn seal_token(&self, nonce: &[u8], data: &mut Vec<u8>) {
        data.resize(data.len() + 16, 0);
        assert!(self.keeper.lock().unwrap().seal_token(nonce, data));
    }

    fn open_token(&self, nonce: &[u8], data: &mut Vec<u8>) -> bool {
        if !self.keeper.lock().unwrap().open_token(nonce, data) {
            return false;
        }
        data.truncate(data.len() - 16);
        true
    }

    fn sign(&self, data: &[u8]) -> [u8; 32] {
        let mut signature = [0; 32];
        assert!(self.keeper.lock().unwrap().sign(data, &mut signature));
        signature
    }

    fn is_fresh(&self, nonce: u128, issued: u64, lifetime: u64) -> bool {
        self.keeper
            .lock()
            .unwrap()
            .is_fresh(nonce, issued, lifetime, self.now)
    }
}

fn host(identity: &Arc<tls::Identity>, is_server: bool, now: u64) -> Host {
    let identity = identity.clone();
    let random = source();
    let mut settings = if is_server {
        server(keyed())
    } else {
        client(keyed())
    };
    settings.max_paths = Some(2);
    let capacity = settings.server.map_or(0, |s| s.max_attempts);
    let keys = crypto::Keeper::new(&[is_server as u8; 64], &[2; 32], capacity);
    assert!(keys.ready());
    let keeper = provider::add_keeper(Box::new(Keys {
        keeper: Mutex::new(keys),
        now: WALL + now,
    }));
    let Ok(endpoint) = Endpoint::new(&settings, keeper, random) else {
        panic!("valid settings");
    };
    let make = move |begun: Begun, config: &_| {
        let Ok(says) = parameters(config, &begun.says) else {
            panic!("valid settings");
        };
        let tokens = provider::add_tokens(move |ip, _port| {
            let ip = Ip::V4(ip.try_into().ok()?);
            Some(issue(keeper, random, ip, WALL + now))
        });
        let session = session(&identity, begun.start.is_server, &says, true);
        Connection::new(begun.start, config, session, source(), tokens)
    };
    let at = if is_server { SERVER } else { CLIENT };
    Host::new(at, endpoint, Box::new(make))
}

fn dial(net: &mut Net<2>, token: Vec<u8>) -> u64 {
    let id = net.hosts[0].dial(net.now, SERVER, token);
    let id = id.expect("a connection");
    net.run(SECOND);
    assert!(net.hosts[0].links[&id].conn.is_confirmed());
    id
}

/// One test, as it counts all entries of the table.
#[test]
fn a_real_tls_works() {
    let identity = Arc::new(tls::Identity::new());
    let host = |is_server, now| host(&identity, is_server, now);
    let start = crate::net::START;
    let mut net = Net::new([host(false, start), host(true, start)]);

    // The first has to show its address by a Retry, and gets tokens.
    net.hosts[1].policy = Policy::Retry;
    let first = dial(&mut net, vec![]);
    let link = net.hosts[0].links.get_mut(&first).expect("a link");
    link.say(vec![4; 100_000]);
    net.run(SECOND);
    let links = &net.hosts[1].links;
    assert!(
        links
            .values()
            .all(|it| it.is_validated && it.heard() == [[4; 100_000]])
    );
    let tokens = std::mem::take(&mut net.hosts[0].tokens);
    assert_eq!(tokens.len(), 2);

    // A later one needs no Retry with a token, but only once, and only with a real one.
    net.hosts[1].policy = Policy::Accept;
    let mut forged = tokens[1].clone();
    forged[3] ^= 1;
    for (token, is_validated) in [(&tokens[0], true), (&tokens[0], false), (&forged, false)] {
        let known: Vec<u64> = net.hosts[1].links.keys().copied().collect();
        dial(&mut net, token.clone());
        let mut links = net.hosts[1].links.iter();
        let new = links.find(|it| !known.contains(it.0)).expect("another");
        assert_eq!(new.1.is_validated, is_validated);
    }

    // The server restarts with the same secret, so that its clients hear that it lost their connections.
    net.hosts[1] = host(true, start);
    for link in net.hosts[0].links.values_mut() {
        link.say(vec![1; 100]);
        assert!(link.conn.lost().is_none());
    }
    net.run(SECOND);
    let reset = net.hosts[0].links.values_mut();
    let reset = reset.map(|it| matches!(it.conn.lost(), Some(Lost::Reset)));
    assert_eq!(reset.filter(|it| *it).count(), 4);

    let last = dial(&mut net, tokens[1].clone());
    assert!(net.hosts[1].links.values().all(|it| it.is_validated));

    // It goes on by another path, whose packets have a nonce of their own.
    net.hosts[0].sockets = vec![place(10)];
    crate::paths::open(&mut net, last, 0);
    net.dead = vec![CLIENT];
    let link = net.hosts[0].links.get_mut(&last).expect("a link");
    link.say(vec![6; 100_000]);
    net.run(5 * SECOND);
    let mut links = net.hosts[1].links.values();
    assert!(links.any(|it| it.heard() == [[6; 100_000]]));
    net.dead.clear();
    let now = net.now;
    let link = net.hosts[0].links.get_mut(&last).expect("a link");
    link.conn.close(now, VarInt::from_u32(7), b"bye".to_vec());
    net.run(20 * SECOND);
    assert!(
        net.hosts
            .iter()
            .all(|it| crate::net::is_empty(&it.endpoint))
    );

    // Nothing is left of any key, session or source of random numbers.
    drop(net);
    assert_eq!(provider::entries(), 0);
}
