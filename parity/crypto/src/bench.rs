//! The operations of rattle/corpus/bench/src/main.rt with `rind` or `aws-lc`, for rattle/corpus/bench.py to time.

use crate::libraries::{AwsLc, Library, Rind};
use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use rustls::{
    ClientConfig, ClientConnection, RootCertStore, ServerConfig, ServerConnection,
    client::Resumption,
    pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime},
    time_provider::TimeProvider,
};
use serde::Deserialize;
use std::{path::Path, sync::Arc, time::Duration};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Jws<'a> {
    protected: &'a str,
    payload: &'a str,
    signature: &'a str,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Header<'a> {
    alg: &'a str,
    #[expect(dead_code, reason = "both look the key up by nothing")]
    kid: &'a str,
    #[expect(dead_code, reason = "it only has to be there")]
    nonce: &'a str,
    url: &'a str,
}

fn is_valid(library: &dyn Library, key: &[u8], url: &str, body: &[u8]) -> Option<Vec<u8>> {
    let jws: Jws = serde_json::from_slice(body).ok()?;
    let header = BASE64_URL_SAFE_NO_PAD.decode(jws.protected).ok()?;
    let header: Header = serde_json::from_slice(&header).ok()?;
    let payload = BASE64_URL_SAFE_NO_PAD.decode(jws.payload).ok()?;
    let signature = BASE64_URL_SAFE_NO_PAD.decode(jws.signature).ok()?;
    let input = format!("{}.{}", jws.protected, jws.payload);
    (header.alg == "ML-DSA-65"
        && header.url == url
        && library.verify(key, input.as_bytes(), &signature))
    .then_some(payload)
}

#[derive(Debug)]
struct Fixed;

impl TimeProvider for Fixed {
    fn current_time(&self) -> Option<UnixTime> {
        Some(UnixTime::since_unix_epoch(Duration::from_secs(1797771600)))
    }
}

/// The same suite, group and signatures as rattle-cat's, and no tickets.
fn configurations(
    library: &dyn Library,
    read: &dyn Fn(&str) -> Vec<u8>,
) -> (Arc<ClientConfig>, Arc<ServerConfig>) {
    let mut provider = library.provider();
    provider
        .kx_groups
        .retain(|it| it.name() == rustls::NamedGroup::X25519MLKEM768);
    provider
        .cipher_suites
        .retain(|it| it.suite() == rustls::CipherSuite::TLS13_AES_256_GCM_SHA384);
    let provider = Arc::new(provider);
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from(read("ROOT")))
        .expect("it is a root");
    let mut client = ClientConfig::builder_with_details(provider.clone(), Arc::new(Fixed))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .expect("it has TLS 1.3")
        .with_root_certificates(roots)
        .with_no_client_auth();
    client.resumption = Resumption::disabled();
    client.alpn_protocols = vec![b"http/1.1".to_vec()];
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(crate::handshake::key()));
    let mut server = ServerConfig::builder_with_details(provider, Arc::new(Fixed))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .expect("it has TLS 1.3")
        .with_no_client_auth()
        .with_single_cert(vec![read("LEAF").into(), read("INTERMEDIATE").into()], key)
        .expect("the key is the leaf's");
    server.send_tls13_tickets = 0;
    server.alpn_protocols = vec![b"http/1.1".to_vec()];
    (Arc::new(client), Arc::new(server))
}

fn handshake(client: &Arc<ClientConfig>, server: &Arc<ServerConfig>) -> bool {
    let name = ServerName::try_from("example.test").expect("it is a name");
    let mut client = ClientConnection::new(client.clone(), name).expect("the configuration works");
    let mut server = ServerConnection::new(server.clone()).expect("the configuration works");
    let mut buffer = vec![];
    while client.is_handshaking() || server.is_handshaking() {
        for (from, to) in [(true, false), (false, true)] {
            buffer.clear();
            let mut write = |out: &mut Vec<u8>| {
                if from {
                    client.write_tls(out)
                } else {
                    server.write_tls(out)
                }
            };
            while write(&mut buffer).expect("a Vec takes all") > 0 {}
            let mut input = &buffer[..];
            while !input.is_empty() {
                if to {
                    client.read_tls(&mut input).expect("a slice gives all");
                    client.process_new_packets().expect("the server is right");
                } else {
                    server.read_tls(&mut input).expect("a slice gives all");
                    server.process_new_packets().expect("the client is right");
                }
            }
        }
    }
    true
}

pub fn run(library: &str, fixtures: &str, operation: u64, count: u64) {
    let library: &dyn Library = match library {
        "rind" => &Rind,
        "aws-lc" => &AwsLc,
        _ => panic!("LIBRARY is rind or aws-lc"),
    };
    let read =
        |name: &str| std::fs::read(Path::new(fixtures).join(name)).expect("patch.py wrote it");
    let found = match operation {
        0 => {
            let (mut secret, mut point) = ([7; 32], [0; 32]);
            point[0] = 9;
            for _ in 0..count {
                let out = library.x25519(&secret, &point).expect("it isn't zero");
                secret = std::mem::replace(&mut point, out.try_into().expect("it has 32 bytes"));
            }
            point[0].into()
        }
        1 => {
            let mut data = vec![7; 16384];
            for _ in 0..count {
                data[0] = library.sha(256, &data)[0];
            }
            data[0].into()
        }
        2 | 3 => {
            let mut data = vec![7; if operation == 2 { 1200 } else { 16384 }];
            let mut iv = [0; 12];
            for i in 0..count {
                iv[0] = i as u8;
                data[0] = library.seal(&[7; 32], iv, &[3; 13], &data)[data.len()];
            }
            data[0].into()
        }
        4 => {
            let (key, url, body) = (
                read("KEY"),
                String::from_utf8(read("URL")).expect("it is text"),
                read("BODY"),
            );
            (0..count)
                .filter(|_| is_valid(library, &key, &url, &body).is_some())
                .count() as u64
        }
        5 => {
            let (client, server) = configurations(library, &read);
            (0..count).filter(|_| handshake(&client, &server)).count() as u64
        }
        _ => panic!("no such OPERATION"),
    };
    println!("{found}");
}
