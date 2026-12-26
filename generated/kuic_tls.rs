//! What `stand_ins::provider` needs of a TLS, by `rustls` on `rind`. The tests of `kuic_connection` and `kuic_endpoint` share it.

use std::sync::Arc;

use rcgen::{CertificateParams, PKCS_ECDSA_P256_SHA256};
use rind::aead;
use rustls::crypto::CryptoProvider;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
use rustls::quic::{self, KeyChange, Space, Suite, Version};
use rustls::{ClientConfig, RootCertStore, ServerConfig, Side};
use stand_ins::provider::{self, HeaderKey, Level, PacketKey, Packets, RetryCheck, Session};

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

pub fn level(keys: quic::Keys) -> Level {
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

    fn retry_check(&self) -> RetryCheck {
        |dst_cid, packet| {
            packet
                .split_last_chunk()
                .is_some_and(|(packet, tag)| retry_tag(dst_cid, packet) == *tag)
        }
    }
}

/// A server with a certificate of its own, and a client that trusts that one, or nobody.
pub fn configs(
    provider: &Arc<CryptoProvider>,
    trusts: bool,
) -> (Arc<ClientConfig>, Arc<ServerConfig>) {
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

/// The tag of a Retry, whose key everyone knows (RFC 9001, section 5.8).
pub fn retry_tag(dst_cid: &[u8], packet: &[u8]) -> [u8; 16] {
    let key = 0xbe0c_690b_9f66_575a_1d76_6b54_e368_c84e_u128.to_be_bytes();
    let nonce = [
        0x46, 0x15, 0x99, 0xd3, 0x5d, 0x63, 0x2b, 0xf2, 0x23, 0x98, 0x25, 0xbb,
    ];
    let key = aead::Key::new(&aead::AES_128_GCM, &key).expect("a key");
    let text = [&[dst_cid.len() as u8], dst_cid, packet].concat();
    let nonce = aead::Nonce::assume_unique_for_key(nonce);
    let tag = key.seal_in_place_separate_tag(nonce, &text, &mut []);
    let tag = tag.expect("a tag");
    tag.as_ref().try_into().expect("16 bytes")
}

/// That of the keys of Initial packets.
pub fn suite(provider: &CryptoProvider) -> Suite {
    let suites = provider.cipher_suites.iter().filter_map(|it| it.tls13());
    suites
        .filter(|it| it.common.suite == rustls::CipherSuite::TLS13_AES_128_GCM_SHA256)
        .find_map(|it| it.quic_suite())
        .expect("the suite of Initial packets")
}

/// A client's session, or a server's, which says this of itself. Its keys take the path into the nonce, but it only says so with `multipath`.
pub fn session(
    provider: &CryptoProvider,
    of: Result<&Arc<ClientConfig>, &Arc<ServerConfig>>,
    says: Vec<u8>,
    multipath: bool,
) -> u64 {
    let tls = match of {
        Err(server) => {
            quic::ServerConnection::new(server.clone(), Version::V1, says).map(Into::into)
        }
        Ok(client) => {
            let name = ServerName::try_from("localhost").expect("a name");
            quic::ClientConnection::new(client.clone(), Version::V1, name, says).map(Into::into)
        }
    };
    provider::add_session(Box::new(Tls {
        tls: tls.expect("a session"),
        suite: suite(provider),
        next: None,
        multipath,
    }))
}

pub fn source(provider: &CryptoProvider) -> u64 {
    let source = provider.secure_random;
    provider::add_random(move |high| {
        let mut bytes = [0; 8];
        source.fill(&mut bytes).expect("random bytes");
        // Close enough to each being as likely, for a test.
        high.checked_add(1)
            .map_or(u64::from_le_bytes(bytes), |end| {
                u64::from_le_bytes(bytes) % end
            })
    })
}
