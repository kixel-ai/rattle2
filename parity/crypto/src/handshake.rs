//! TLS between rattle-cat's engines, in the proven program, and `rustls` with either library, in both directions.

use crate::{
    driver::{Driver, hex, unhex},
    libraries::{ALL, Library},
};
use rustls::{
    ClientConfig, ClientConnection, Connection, RootCertStore, ServerConfig, ServerConnection,
    pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime},
    time_provider::TimeProvider,
};
use std::{
    io::{Read, Write},
    sync::Arc,
    time::Duration,
};

const CHAIN: &str = ".tmp/third-party/src/rattle_tls/testdata/pki/chain2";
const NAME: &str = "example.test";
/// When that chain is valid.
const NOW: u64 = 1797771600;
/// Where the leaf's key comes from: rattle-pki makes it from this name's SHAKE-256.
const KEY_NAME: &[u8] = b"rattle-pki fixture leaf";
const SEED: &str = "4b393e2736ad924f4100c2046911e9afed1af38a724090b01acec2f1a55c8a44";

/// The leaf's key, as RFC 9881's PKCS #8 for a seed.
pub fn key() -> Vec<u8> {
    hex::decode(format!(
        "3034020100300b060960864801650304031204228020{SEED}"
    ))
    .expect("it is hex")
}

#[derive(Debug)]
struct Fixed(u64);

impl TimeProvider for Fixed {
    fn current_time(&self) -> Option<UnixTime> {
        Some(UnixTime::since_unix_epoch(Duration::from_secs(self.0)))
    }
}

fn certificate(name: &str) -> Vec<u8> {
    std::fs::read(format!("{CHAIN}/{name}.der")).expect("fetch.sh got it")
}

/// What differs from a handshake that works.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Twist {
    Nothing,
    /// The client wants another name.
    Name,
    /// It is 20 years later.
    Time,
    /// The leaf's signature has another bit.
    Certificate,
    /// `rustls` has only X25519.
    Classical,
    /// The first record of the server's data has another bit.
    Record,
}

const TWISTS: [Twist; 6] = [
    Twist::Nothing,
    Twist::Name,
    Twist::Time,
    Twist::Certificate,
    Twist::Classical,
    Twist::Record,
];

impl Twist {
    fn now(self) -> u64 {
        NOW + if self == Self::Time {
            20 * 365 * 86400
        } else {
            0
        }
    }

    fn name(self) -> &'static str {
        if self == Self::Name {
            "other.test"
        } else {
            NAME
        }
    }

    fn leaf(self) -> Vec<u8> {
        let mut leaf = certificate("leaf");
        if self == Self::Certificate {
            *leaf.last_mut().expect("it has bytes") ^= 1;
        }
        leaf
    }
}

/// One side, as bytes in and bytes out.
trait Side {
    /// Takes what the other side sent, and gives what this one sends.
    fn take(&mut self, input: &[u8]) -> Vec<u8>;
    fn send(&mut self, data: &[u8]) -> Vec<u8>;
    fn close(&mut self) -> Vec<u8>;
    /// All data so far.
    fn received(&self) -> &[u8];
    fn is_complete(&self) -> bool;
    /// Whether the other side said that it sends no more.
    fn is_closed(&self) -> bool;
    fn failure(&self) -> Option<&str>;
}

struct Theirs {
    driver: Driver,
    now: u64,
    pending: Vec<u8>,
    received: Vec<u8>,
    is_complete: bool,
    is_closed: bool,
    failure: Option<String>,
}

impl Theirs {
    fn start(is_client: bool, twist: Twist) -> Self {
        let mut driver = Driver::start("tlscli");
        let random = || hex(&rand::random::<[u8; 32]>());
        let name = hex(twist.name().as_bytes());
        let id = driver.ask(&if is_client {
            format!(
                "client-new {} {name} {} {}{} {}",
                hex(&certificate("root")),
                random(),
                random(),
                random(),
                random()
            )
        } else {
            let chain = [certificate("leaf"), certificate("int")]
                .map(|it| hex(&it))
                .join(" ");
            format!(
                "server-new {chain} {} {} {} {} {} {}",
                hex(NAME.as_bytes()),
                hex(KEY_NAME),
                random(),
                random(),
                random(),
                random()
            )
        });
        assert_eq!(id, "0");
        Self {
            driver,
            now: twist.now(),
            pending: vec![],
            received: vec![],
            is_complete: false,
            is_closed: false,
            failure: None,
        }
    }

    /// How much of the event it took, and what it wants to send.
    fn event(&mut self, event: &str) -> (usize, Vec<u8>) {
        let answer = self.driver.ask(&format!("event 0 {} {event}", self.now));
        let mut words = answer.split(' ');
        let consumed = words
            .next()
            .and_then(|it| it.parse().ok())
            .expect("it starts with a number");
        let mut out = vec![];
        for action in words {
            match action.split_once(':').unwrap_or((action, "")) {
                // Each has all that is still to be written.
                ("write", bytes) => out = unhex(bytes),
                ("complete", facts) => {
                    // TLS 1.3, TLS_AES_256_GCM_SHA384, X25519MLKEM768 and ML-DSA-65.
                    let facts: Vec<&str> = facts.split(':').collect();
                    let right = [0x0304, 0x1302, 0x11ec, 0x0905].map(|it: u16| it.to_string());
                    assert_eq!(facts[1..5], right);
                    self.is_complete = true;
                }
                ("data", bytes) => self.received.extend(unhex(bytes)),
                ("eof", clean) => self.is_closed = clean == "1",
                ("fail", alert) => self.failure = Some(format!("alert {alert}")),
                ("need" | "close", _) => {}
                other => panic!("an unknown action {other:?}"),
            }
        }
        if !out.is_empty() {
            let (_, more) = self.event(&format!("write-completed {}", out.len()));
            out.extend(more);
        }
        (consumed, out)
    }
}

impl Side for Theirs {
    fn take(&mut self, input: &[u8]) -> Vec<u8> {
        self.pending.extend(input);
        let mut out = vec![];
        loop {
            let (consumed, more) = self.event(&format!("net-input {}", hex(&self.pending)));
            out.extend(more);
            self.pending.drain(..consumed);
            if consumed == 0 || self.pending.is_empty() {
                return out;
            }
        }
    }

    fn send(&mut self, data: &[u8]) -> Vec<u8> {
        let (consumed, out) = self.event(&format!("app-send {}", hex(data)));
        assert_eq!(consumed, data.len());
        out
    }

    fn close(&mut self) -> Vec<u8> {
        self.event("app-close").1
    }

    fn received(&self) -> &[u8] {
        &self.received
    }

    fn is_complete(&self) -> bool {
        self.is_complete
    }

    fn is_closed(&self) -> bool {
        self.is_closed
    }

    fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }
}

struct Rustls {
    connection: Connection,
    received: Vec<u8>,
    is_closed: bool,
    failure: Option<String>,
}

impl Rustls {
    fn start(library: &dyn Library, is_client: bool, twist: Twist) -> Self {
        let mut provider = library.provider();
        if twist == Twist::Classical {
            provider
                .kx_groups
                .retain(|it| it.name() == rustls::NamedGroup::X25519);
            assert_eq!(provider.kx_groups.len(), 1);
        }
        let (provider, time) = (Arc::new(provider), Arc::new(Fixed(twist.now())));
        let versions = &[&rustls::version::TLS13];
        let connection = if is_client {
            let mut roots = RootCertStore::empty();
            roots
                .add(CertificateDer::from(certificate("root")))
                .expect("it is a root");
            let mut config = ClientConfig::builder_with_details(provider, time)
                .with_protocol_versions(versions)
                .expect("it has TLS 1.3")
                .with_root_certificates(roots)
                .with_no_client_auth();
            config.alpn_protocols = vec![b"http/1.1".to_vec()];
            let name = ServerName::try_from(twist.name()).expect("it is a name");
            ClientConnection::new(Arc::new(config), name)
                .expect("the configuration works")
                .into()
        } else {
            let chain = vec![twist.leaf().into(), certificate("int").into()];
            let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key()));
            let mut config = ServerConfig::builder_with_details(provider, time)
                .with_protocol_versions(versions)
                .expect("it has TLS 1.3")
                .with_no_client_auth()
                .with_single_cert(chain, key)
                .expect("the key is the leaf's");
            config.alpn_protocols = vec![b"http/1.1".to_vec()];
            ServerConnection::new(Arc::new(config))
                .expect("the configuration works")
                .into()
        };
        Self {
            connection,
            received: vec![],
            is_closed: false,
            failure: None,
        }
    }

    fn written(&mut self) -> Vec<u8> {
        let mut out = vec![];
        while self.connection.wants_write() {
            self.connection
                .write_tls(&mut out)
                .expect("a Vec takes all");
        }
        out
    }
}

impl Side for Rustls {
    fn take(&mut self, mut input: &[u8]) -> Vec<u8> {
        while !input.is_empty() && self.failure.is_none() {
            self.connection
                .read_tls(&mut input)
                .expect("a slice gives all");
            match self.connection.process_new_packets() {
                Ok(state) => {
                    let start = self.received.len();
                    self.received
                        .resize(start + state.plaintext_bytes_to_read(), 0);
                    self.connection
                        .reader()
                        .read_exact(&mut self.received[start..])
                        .expect("it has as much");
                    self.is_closed = state.peer_has_closed();
                }
                Err(error) => self.failure = Some(format!("{error:?}")),
            }
        }
        self.written()
    }

    fn send(&mut self, data: &[u8]) -> Vec<u8> {
        self.connection
            .writer()
            .write_all(data)
            .expect("it buffers them");
        self.written()
    }

    fn close(&mut self) -> Vec<u8> {
        self.connection.send_close_notify();
        self.written()
    }

    fn received(&self) -> &[u8] {
        &self.received
    }

    fn is_complete(&self) -> bool {
        !self.connection.is_handshaking()
    }

    fn is_closed(&self) -> bool {
        self.is_closed
    }

    fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }
}

/// Carries what this side sends to the other and back, until both are silent.
fn settle<'a>(mut sent: Vec<u8>, from: &'a mut dyn Side, to: &'a mut dyn Side) {
    let mut sides = [to, from];
    while !sent.is_empty() {
        sent = sides[0].take(&sent);
        sides.reverse();
    }
}

/// How it ended: none if both got all of the other's data and end, or else what each said.
fn converse(client: &mut dyn Side, server: &mut dyn Side, twist: Twist) -> [Option<String>; 2] {
    let hello = client.take(&[]);
    settle(hello, client, server);
    let failures = |client: &dyn Side, server: &dyn Side| {
        [
            client.failure().map(String::from),
            server.failure().map(String::from),
        ]
    };
    if !client.is_complete()
        || !server.is_complete()
        || client.failure().is_some()
        || server.failure().is_some()
    {
        return failures(client, server);
    }
    // Several records each way. The engine takes less than 49,920 bytes at once.
    let request: Vec<u8> = (0..40_000).map(|it| it as u8).collect();
    let answer: Vec<u8> = (0..49_000).map(|it| (it * 7) as u8).collect();
    let sent = client.send(&request);
    settle(sent, client, server);
    let mut sent = server.send(&answer);
    if twist == Twist::Record {
        sent[100] ^= 1;
    }
    settle(sent, server, client);
    if client.failure().is_some() || server.failure().is_some() {
        assert!(
            client.received().is_empty(),
            "it gave data that wasn't sent"
        );
        return failures(client, server);
    }
    assert!(server.received() == request && client.received() == answer);
    let sent = client.close();
    settle(sent, client, server);
    let sent = server.close();
    settle(sent, server, client);
    assert!(client.is_closed() && server.is_closed());
    [None, None]
}

pub fn check() {
    for library in ALL {
        for is_client in [true, false] {
            for twist in TWISTS {
                // Only the server has a certificate to damage, and `server-new` has a fixture's.
                if twist == Twist::Certificate && !is_client {
                    continue;
                }
                let mut theirs = Theirs::start(is_client, twist);
                let mut ours = Rustls::start(library, !is_client, twist);
                let [client, server] = if is_client {
                    converse(&mut theirs, &mut ours, twist)
                } else {
                    converse(&mut ours, &mut theirs, twist)
                };
                let role = if is_client { "client" } else { "server" };
                println!(
                    "Rattle's {role} and rustls with {}, {twist:?}: client {client:?}, server {server:?}",
                    library.name()
                );
                let refuses = match twist {
                    Twist::Nothing => !(client.is_some() || server.is_some()),
                    // The one with nothing in common, and the one who hears it.
                    Twist::Classical => server.is_some() && client.is_some(),
                    _ => client.is_some(),
                };
                assert!(refuses);
            }
        }
    }
}
