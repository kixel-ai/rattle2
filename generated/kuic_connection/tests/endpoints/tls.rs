//! Two connections with TLS 1.3 by `rustls` on `rind`, as `stand_ins::provider` takes it from any TLS.

use std::sync::Arc;

use kuic_connection::{Connection, Invalid, Lost, Open, VarInt, defaults};
use rcgen::{CertificateParams, PKCS_ECDSA_P256_SHA256};
use rustls::crypto::CryptoProvider;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
use rustls::quic::{self, KeyChange, Space, Suite, Version};
use rustls::{ClientConfig, RootCertStore, ServerConfig, Side};
use stand_ins::provider::{self, HeaderKey, Level, PacketKey, Packets, Session};

use crate::net::{Datagram, End, LATENCY, MILLI, SERVER_AT, START, Setup, start};

struct Header(Box<dyn quic::HeaderProtectionKey>);

impl HeaderKey for Header {
    fn sample_len(&self) -> u8 {
        self.0.sample_len() as u8
    }

    fn mask(&self, number_at: usize, packet: &mut [u8], hides: bool) {
        let (header, sample) = packet.split_at_mut(number_at + 4);
        let sample = &sample[..self.0.sample_len()];
        let (first, rest) = header.split_first_mut().expect("a header");
        let number = &mut rest[number_at - 1..];
        if hides {
            let len = usize::from(*first & 3) + 1;
            self.0.encrypt_in_place(sample, first, &mut number[..len])
        } else {
            self.0.decrypt_in_place(sample, first, number)
        }
        .expect("a sample and a number of the right lengths");
    }
}

struct Key(Box<dyn quic::PacketKey>);

impl PacketKey for Key {
    fn tag_len(&self) -> u8 {
        self.0.tag_len() as u8
    }

    fn seal(&self, path: u32, number: u64, packet: &mut [u8], header_len: usize) {
        let (header, rest) = packet.split_at_mut(header_len);
        let (payload, end) = rest.split_at_mut(rest.len() - self.0.tag_len());
        let tag = self
            .0
            .encrypt_in_place_for_path(path, number, header, payload);
        end.copy_from_slice(tag.expect("a packet is never too long").as_ref());
    }

    fn open(&self, path: u32, number: u64, packet: &mut [u8], header_len: usize) -> Option<usize> {
        let (header, payload) = packet.split_at_mut(header_len);
        let opened = self
            .0
            .decrypt_in_place_for_path(path, number, header, payload)
            .ok()?;
        Some(opened.len())
    }
}

fn packets(seal: Box<dyn quic::PacketKey>, open: Box<dyn quic::PacketKey>) -> Packets {
    Packets {
        seals: seal.confidentiality_limit(),
        failures: open.integrity_limit(),
        seal: Box::new(Key(seal)),
        open: Box::new(Key(open)),
    }
}

fn level(keys: quic::Keys) -> Level {
    Level {
        hide: Box::new(Header(keys.local.header)),
        show: Box::new(Header(keys.remote.header)),
        packets: packets(keys.local.packet, keys.remote.packet),
    }
}

struct Tls {
    tls: quic::Connection,
    /// For the Initial packets.
    suite: Suite,
    next: Option<quic::Secrets>,
    /// Whether it says that several paths may share its keys.
    multipath: bool,
}

impl Session for Tls {
    fn initial_keys(&mut self, dst_cid: &[u8], is_server: bool) -> Level {
        let side = if is_server {
            Side::Server
        } else {
            Side::Client
        };
        level(self.suite.keys(dst_cid, side, Version::V1))
    }

    fn next_keys(&mut self) -> Packets {
        let keys = self.next.as_mut().expect("1-RTT").next_packet_keys();
        packets(keys.local, keys.remote)
    }

    fn read(&mut self, level: u8, bytes: &[u8]) -> Result<bool, (u64, String)> {
        let knew = self.params().is_some();
        let space = match level {
            0 => Space::Initial,
            1 => Space::Handshake,
            _ => Space::ApplicationData,
        };
        self.tls.read_hs_in_space(bytes, space).map_err(|error| {
            let alert = self.tls.alert().map_or(80, u8::from);
            (0x100 + u64::from(alert), error.to_string())
        })?;
        Ok(!knew && self.params().is_some())
    }

    fn write(&mut self, out: &mut Vec<u8>) -> Option<Level> {
        match self.tls.write_hs(out)? {
            KeyChange::Handshake { keys } => Some(level(keys)),
            KeyChange::OneRtt { keys, next } => {
                self.next = Some(next);
                Some(level(keys))
            }
        }
    }

    fn is_handshaking(&self) -> bool {
        self.tls.is_handshaking()
    }

    fn params(&self) -> Option<Vec<u8>> {
        self.tls.quic_transport_parameters().map(<[u8]>::to_vec)
    }

    fn multipath(&self) -> bool {
        self.multipath
    }

    /// No server here asks for one.
    fn is_retry(&self, _dst_cid: &[u8], _packet: &[u8]) -> bool {
        false
    }
}

/// A server with a certificate of its own, and a client that trusts that one, or nobody.
fn configs(provider: &Arc<CryptoProvider>, trusts: bool) -> (Arc<ClientConfig>, Arc<ServerConfig>) {
    let key = rind_rcgen::KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).expect("a key");
    let mut params = CertificateParams::new(vec!["localhost".into()]).expect("a name");
    // Without a backend of its own, `rcgen` can't draw one.
    params.serial_number = Some(1_u64.into());
    let certificate: CertificateDer<'static> = params.self_signed(&key).expect("signed").into();
    let key = PrivateKeyDer::from(PrivatePkcs8KeyDer::from(key.serialize_der()));
    let mut roots = RootCertStore::empty();
    if trusts {
        roots.add(certificate.clone()).expect("a root");
    }
    let client = ClientConfig::builder_with_provider(provider.clone())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .expect("TLS 1.3")
        .with_root_certificates(roots)
        .with_no_client_auth();
    let server = ServerConfig::builder_with_provider(provider.clone())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .expect("TLS 1.3")
        .with_no_client_auth()
        .with_single_cert(vec![certificate], key)
        .expect("a certificate");
    (Arc::new(client), Arc::new(server))
}

/// Both ends of a connection.
fn ends(trusts: bool) -> [End; 2] {
    try_ends(trusts, None, false).map(|it| it.unwrap_or_else(|_| panic!("valid settings")))
}

fn try_ends(trusts: bool, max_paths: Option<u8>, multipath: bool) -> [Result<End, Invalid>; 2] {
    let provider = Arc::new(rind_rustls::default_provider());
    let (client, server) = configs(&provider, trusts);
    let suites = provider.cipher_suites.iter().filter_map(|it| it.tls13());
    let suite = suites
        .filter(|it| it.common.suite == rustls::CipherSuite::TLS13_AES_128_GCM_SHA256)
        .find_map(|it| it.quic_suite())
        .expect("the suite of Initial packets");
    let mut setup = Setup::new();
    setup.config = defaults();
    setup.config.max_paths = max_paths;
    [false, true].map(|is_server| {
        let (from, says) = start(START, is_server, &setup);
        let tls = if is_server {
            quic::ServerConnection::new(server.clone(), Version::V1, says).map(Into::into)
        } else {
            let name = ServerName::try_from("localhost").expect("a name");
            quic::ClientConnection::new(client.clone(), Version::V1, name, says).map(Into::into)
        };
        let session = provider::add_session(Box::new(Tls {
            tls: tls.expect("a session"),
            suite,
            next: None,
            multipath,
        }));
        let source = provider.secure_random;
        let random = provider::add_random(move |high| {
            let mut bytes = [0; 8];
            source.fill(&mut bytes).expect("random bytes");
            // Close enough to each being as likely, for a test.
            high.checked_add(1)
                .map_or(u64::from_le_bytes(bytes), |end| {
                    u64::from_le_bytes(bytes) % end
                })
        });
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
