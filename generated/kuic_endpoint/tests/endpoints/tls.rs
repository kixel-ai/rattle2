//! Two endpoints with TLS 1.3, tokens and stateless resets by `rustls` on `rind`, as a program would have them.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use kuic_endpoint::{Begun, Connection, Endpoint, Ip, Lost, VarInt, issue, parameters};
use rind::{aead, hkdf, hmac};
use rustls::crypto::CryptoProvider;
use rustls::quic::Version;
use rustls::{ClientConfig, ServerConfig, Side};
use stand_ins::provider::{self, Keeper, Level};

use crate::net::{CLIENT, Host, Net, Policy, SECOND, SERVER, WALL, client, keyed, place, server};
use crate::session::{configs, level, retry_tag, session, source, suite};

/// The keys of an endpoint, from a secret of its own.
struct Keys {
    provider: Arc<CryptoProvider>,
    tokens: hkdf::Prk,
    resets: hmac::Key,
    used: Mutex<HashSet<u128>>,
}

impl Keys {
    fn new(provider: &Arc<CryptoProvider>, secret: &[u8; 32]) -> Keys {
        Keys {
            provider: provider.clone(),
            tokens: hkdf::Salt::new(&hkdf::HKDF_SHA256, b"tokens")
                .extract(secret)
                .expect("a key"),
            resets: hmac::Key::new(&hmac::HMAC_SHA256, &[&secret[..], b"resets"].concat()),
            used: Mutex::default(),
        }
    }

    /// Each token has a key of its own, so the cipher's nonce may be zero.
    fn token_key(&self, nonce: &[u8]) -> aead::Key {
        let info = [nonce];
        let okm = self.tokens.expand(&info, &aead::AES_256_GCM);
        aead::Key::from(okm.expect("a key"))
    }
}

fn zero() -> aead::Nonce {
    aead::Nonce::assume_unique_for_key([0; 12])
}

impl Keeper for Keys {
    fn initial_keys(&self, dst_cid: &[u8]) -> Option<Level> {
        let suite = suite(&self.provider);
        Some(level(suite.keys(dst_cid, Side::Server, Version::V1)))
    }

    fn retry_tag(&self, dst_cid: &[u8], packet: &[u8]) -> [u8; 16] {
        retry_tag(dst_cid, packet)
    }

    fn seal_token(&self, nonce: &[u8], data: &mut Vec<u8>) {
        let sealed = self
            .token_key(nonce)
            .seal_in_place_append_tag(zero(), &[], data);
        sealed.expect("a token is never too long");
    }

    fn open_token(&self, nonce: &[u8], data: &mut Vec<u8>) -> bool {
        let len = self.token_key(nonce).open_in_place(zero(), &[], data);
        let len = len.map(|it| it.len());
        len.map(|it| data.truncate(it)).is_ok()
    }

    fn sign(&self, data: &[u8]) -> [u8; 32] {
        let tag = hmac::sign(&self.resets, data);
        tag.as_ref().try_into().expect("32 bytes")
    }

    fn is_fresh(&self, nonce: u128, _issued: u64, _lifetime: u64) -> bool {
        self.used.lock().expect("no panic").insert(nonce)
    }
}

type Configs = (Arc<ClientConfig>, Arc<ServerConfig>);

/// `now` is the time of the whole test, for the tokens.
fn host(
    provider: &Arc<CryptoProvider>,
    (client_tls, server_tls): &Configs,
    is_server: bool,
    now: u64,
) -> Host {
    let keeper = provider::add_keeper(Box::new(Keys::new(provider, &[is_server as u8; 32])));
    let random = source(provider);
    let mut settings = if is_server {
        server(keyed())
    } else {
        client(keyed())
    };
    settings.max_paths = Some(2);
    let Ok(endpoint) = Endpoint::new(&settings, keeper, random) else {
        panic!("valid settings");
    };
    let of = provider.clone();
    let (client_tls, server_tls) = (client_tls.clone(), server_tls.clone());
    let make = move |begun: Begun, config: &_| {
        let Ok(says) = parameters(config, &begun.says) else {
            panic!("valid settings");
        };
        let peers = if begun.start.is_server {
            Err(&server_tls)
        } else {
            Ok(&client_tls)
        };
        let tokens = provider::add_tokens(move |ip, _port| {
            let ip = Ip::V4(ip.try_into().ok()?);
            Some(issue(keeper, random, ip, WALL + now))
        });
        let session = session(&of, peers, says, true);
        Connection::new(begun.start, config, session, source(&of), tokens)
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
    let provider = Arc::new(rind_rustls::default_provider());
    let configs = configs(&provider, true);
    let host = |is_server, now| host(&provider, &configs, is_server, now);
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
