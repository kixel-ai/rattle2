//! QUIC's use of TLS, by `rustls` on `rind`, as functions that Rattle can declare.
//!
//! Those take numbers, slices and opaque types, and return no `Option` or `Result` of one. So a type here may hold nothing,
//! and then each of its functions refuses. They check each length, and never panic themselves, since a panic that reaches
//! Rattle aborts.

use std::sync::Arc;
use std::sync::atomic::{Ordering, compiler_fence};

use rcgen::{CertificateParams, PKCS_ECDSA_P256_SHA256};
use rustls::client::Resumption;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
use rustls::quic::{self, Connection, KeyChange, Space, Version};
use rustls::{ClientConfig, RootCertStore, ServerConfig};

/// The name that an [`Identity`]'s certificate is for.
const NAME: &str = "localhost";

/// A certificate for `localhost`, and what a server that has it and a client that trusts only it are set up with.
pub struct Identity(Option<(Arc<ClientConfig>, Arc<ServerConfig>)>);

impl Identity {
    /// Makes a new key, and signs its certificate with it.
    #[expect(clippy::new_without_default, reason = "each is another key")]
    pub fn new() -> Identity {
        Identity(configs(true).ok())
    }

    /// The same test pair with an empty trust store, to exercise unknown_ca.
    pub fn untrusted() -> Identity {
        Identity(configs(false).ok())
    }
}

fn configs(
    trusts: bool,
) -> Result<(Arc<ClientConfig>, Arc<ServerConfig>), Box<dyn std::error::Error>> {
    let key = rind_rcgen::KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)?;
    let mut params = CertificateParams::new(vec![NAME.into()])?;
    // Without a backend of its own, `rcgen` can't draw one.
    params.serial_number = Some(1u64.into());
    let certificate: CertificateDer<'static> = params.self_signed(&key)?.into();
    let key = PrivateKeyDer::from(PrivatePkcs8KeyDer::from(key.serialize_der()));

    let provider = Arc::new(rind_rustls::default_provider());
    let mut roots = RootCertStore::empty();
    if trusts {
        roots.add(certificate.clone())?;
    }
    let mut client = ClientConfig::builder_with_provider(provider.clone())
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_root_certificates(roots)
        .with_no_client_auth();
    // Each handshake is a whole one. A resumed client also has the server's old parameters before that sends any.
    client.resumption = Resumption::disabled();
    let server = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_no_client_auth()
        .with_single_cert(vec![certificate], key)?;
    Ok((Arc::new(client), Arc::new(server)))
}

/// One side of a handshake.
pub struct Session {
    /// None once it failed.
    tls: Option<Connection>,
    flight: Vec<u8>,
    keys: Level,
    next: Option<quic::Secrets>,
    received: Option<u8>,
    known: bool,
    confirmed: bool,
}

/// Keys waiting to be moved out exactly once. A key update only replaces packet keys.
#[derive(Default)]
pub struct Level {
    seal: PacketKey,
    open: PacketKey,
    hide: HeaderKey,
    show: HeaderKey,
}

/// What [`Session::write`] says of the keys for all that it writes later.
pub const SAME_KEYS: u8 = 0;
pub const HANDSHAKE_KEYS: u8 = 1;
pub const DATA_KEYS: u8 = 2;

impl Session {
    fn new(tls: Option<Connection>) -> Session {
        Session {
            tls,
            flight: Vec::new(),
            keys: Level::default(),
            next: None,
            received: None,
            known: false,
            confirmed: false,
        }
    }

    /// A client that sends these transport parameters.
    pub fn client(identity: &Identity, params: &[u8]) -> Session {
        Session::new(identity.0.as_ref().and_then(|(client, _)| {
            let name = ServerName::try_from(NAME).ok()?;
            quic::ClientConnection::new(client.clone(), Version::V1, name, params.to_vec())
                .ok()
                .map(Connection::Client)
        }))
    }

    pub fn server(identity: &Identity, params: &[u8]) -> Session {
        Session::new(identity.0.as_ref().and_then(|(_, server)| {
            quic::ServerConnection::new(server.clone(), Version::V1, params.to_vec())
                .ok()
                .map(Connection::Server)
        }))
    }

    /// Takes what the peer wrote with these keys, one of [`SAME_KEYS`], for none, and the others. Once this is false, the
    /// session has failed.
    pub fn read(&mut self, keys: u8, bytes: &[u8]) -> bool {
        self.read_hs(keys, bytes) < 2
    }

    /// 0 for more, 1 when negotiation first becomes known, otherwise a QUIC transport error.
    pub fn read_hs(&mut self, keys: u8, bytes: &[u8]) -> u64 {
        let Some(tls) = &mut self.tls else {
            return self.fail(0x10a);
        };
        // rustls checks message alignment. The first bytes are in Initial
        // and later flights cannot go backwards. Read and write advance
        // separately: a client may read both server flights before writing.
        if self.received.map_or(keys != SAME_KEYS, |last| keys < last)
            || (keys == DATA_KEYS && tls.is_handshaking())
        {
            return self.fail(0x10a);
        }
        self.received = Some(keys);
        let space = match keys {
            SAME_KEYS => Space::Initial,
            HANDSHAKE_KEYS => Space::Handshake,
            DATA_KEYS => Space::ApplicationData,
            _ => return self.fail(0x10a),
        };
        if tls.read_hs_in_space(bytes, space).is_err() {
            let code = tls
                .alert()
                .map_or(0xa, |alert| 0x100 + u64::from(u8::from(alert)));
            return self.fail(code);
        }
        // As in kuic, SNI alone is premature after a HelloRetryRequest.
        let named = matches!(tls, Connection::Server(s) if s.server_name().is_some());
        let retried =
            tls.handshake_kind() == Some(rustls::HandshakeKind::FullWithHelloRetryRequest);
        if !self.known
            && (tls.alpn_protocol().is_some() || named && !retried || !tls.is_handshaking())
        {
            self.known = true;
            return 1;
        }
        0
    }

    fn fail(&mut self, code: u64) -> u64 {
        *self = Self::new(None);
        code
    }

    pub fn live(&self) -> bool {
        self.tls.is_some() || self.confirmed
    }

    pub fn has_params(&self) -> bool {
        self.tls
            .as_ref()
            .is_some_and(|tls| tls.quic_transport_parameters().is_some())
    }

    /// Only clients need to keep reading TLS tickets after confirmation.
    pub fn confirm(&mut self) -> bool {
        if !self.is_done() {
            return false;
        }
        if matches!(self.tls, Some(Connection::Server(_))) {
            self.tls = None;
            self.flight.clear();
            self.confirmed = true;
        }
        true
    }

    pub fn take_keys(&mut self) -> Level {
        std::mem::take(&mut self.keys)
    }

    pub fn next_keys(&mut self) -> Level {
        let Some(next) = &mut self.next else {
            return Level::default();
        };
        let keys = next.next_packet_keys();
        Level {
            seal: PacketKey(Some(keys.local)),
            open: PacketKey(Some(keys.remote)),
            ..Level::default()
        }
    }

    /// Writes the next [`flight`](Session::flight), which goes out with the keys from before this call.
    pub fn write(&mut self) -> u8 {
        self.flight.clear();
        let Some(tls) = &mut self.tls else {
            return SAME_KEYS;
        };
        let (change, keys) = match tls.write_hs(&mut self.flight) {
            None => return SAME_KEYS,
            Some(KeyChange::Handshake { keys }) => (HANDSHAKE_KEYS, keys),
            Some(KeyChange::OneRtt { keys, next }) => {
                self.next = Some(next);
                (DATA_KEYS, keys)
            }
        };
        self.keys = Level::from(keys);
        change
    }

    pub fn flight(&self) -> &[u8] {
        &self.flight
    }

    /// Whether the handshake is over, and hasn't failed.
    pub fn is_done(&self) -> bool {
        self.confirmed || self.tls.as_ref().is_some_and(|tls| !tls.is_handshaking())
    }

    /// The transport parameters that the peer sent, or none yet.
    pub fn peer_params(&self) -> &[u8] {
        self.tls
            .as_ref()
            .and_then(|tls| tls.quic_transport_parameters())
            .unwrap_or_default()
    }
}

impl From<quic::Keys> for Level {
    fn from(keys: quic::Keys) -> Self {
        Self {
            seal: PacketKey(Some(keys.local.packet)),
            open: PacketKey(Some(keys.remote.packet)),
            hide: HeaderKey(Some(keys.local.header)),
            show: HeaderKey(Some(keys.remote.header)),
        }
    }
}

impl Level {
    /// RFC 9001 sections 5.1 and 5.2, independent of the negotiated TLS suite.
    pub fn initial(dst: &[u8], server: bool) -> Self {
        if dst.len() > 20 {
            return Self::default();
        }
        let side = if server {
            rustls::Side::Server
        } else {
            rustls::Side::Client
        };
        rind_rustls::default_provider()
            .cipher_suites
            .iter()
            .find(|suite| suite.suite() == rustls::CipherSuite::TLS13_AES_128_GCM_SHA256)
            .and_then(|suite| suite.tls13()?.quic_suite())
            .map(|suite| Self::from(suite.keys(dst, side, Version::V1)))
            .unwrap_or_default()
    }

    /// The key for what this side sends. Each of these four takes the key out.
    pub fn seal_key(&mut self) -> PacketKey {
        PacketKey(self.seal.0.take())
    }

    pub fn open_key(&mut self) -> PacketKey {
        PacketKey(self.open.0.take())
    }

    pub fn hide_key(&mut self) -> HeaderKey {
        HeaderKey(self.hide.0.take())
    }

    pub fn show_key(&mut self) -> HeaderKey {
        HeaderKey(self.show.0.take())
    }
}

/// Overwrites the bytes with zeros, also where the compiler sees that nobody reads them again, which lets it leave out a `fill`.
fn wipe(bytes: &mut [u8]) {
    for byte in bytes {
        // SAFETY: a reference may be written through.
        unsafe { std::ptr::write_volatile(byte, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

/// Protects what is after a packet's header, in one direction.
#[derive(Default)]
pub struct PacketKey(Option<Box<dyn quic::PacketKey>>);

impl PacketKey {
    pub fn confidentiality_limit(&self) -> u64 {
        self.0.as_ref().map_or(0, |k| k.confidentiality_limit())
    }

    pub fn integrity_limit(&self) -> u64 {
        self.0.as_ref().map_or(0, |k| k.integrity_limit())
    }

    /// 0 if there is no key.
    pub fn tag_len(&self) -> u8 {
        self.0
            .as_ref()
            .map_or(0, |key| u8::try_from(key.tag_len()).unwrap_or(0))
    }

    /// Encrypts all between the header and the tag, and writes the tag at the end. If it can't, it wipes that instead, so
    /// that nobody sends it in the clear.
    pub fn seal(&self, path: u32, number: u64, packet: &mut [u8], header_len: usize) -> bool {
        let is_sealed = self.try_seal(path, number, packet, header_len).is_some();
        if !is_sealed {
            wipe(packet.get_mut(header_len..).unwrap_or_default());
        }
        is_sealed
    }

    fn try_seal(&self, path: u32, number: u64, packet: &mut [u8], header_len: usize) -> Option<()> {
        let key = self.0.as_ref()?;
        let (header, rest) = packet.split_at_mut_checked(header_len)?;
        let (payload, room) = rest.split_at_mut_checked(rest.len().checked_sub(key.tag_len())?)?;
        let tag = key
            .encrypt_in_place_for_path(path, number, header, payload)
            .ok()?;
        room.copy_from_slice(tag.as_ref());
        Some(())
    }

    /// Decrypts a payload with its tag in place, and returns whether it is genuine. If it is, its first `plain_len` bytes
    /// are the plain ones, and if not, `plain_len` is 0.
    pub fn open(
        &self,
        path: u32,
        number: u64,
        header: &[u8],
        payload: &mut [u8],
        plain_len: &mut usize,
    ) -> bool {
        let plain = self.0.as_ref().and_then(|key| {
            key.decrypt_in_place_for_path(path, number, header, payload)
                .ok()
        });
        *plain_len = plain.map_or(0, <[u8]>::len);
        plain.is_some()
    }
}

/// Hides packet numbers, in one direction (RFC 9001, section 5.4).
#[derive(Default)]
pub struct HeaderKey(Option<Box<dyn quic::HeaderProtectionKey>>);

impl HeaderKey {
    /// 0 if there is no key.
    pub fn sample_len(&self) -> u8 {
        self.0
            .as_ref()
            .map_or(0, |key| u8::try_from(key.sample_len()).unwrap_or(0))
    }

    /// Hides the number at `number_at`. Without a key, or if the packet is too short, it changes nothing.
    pub fn hide(&self, number_at: usize, packet: &mut [u8]) -> bool {
        self.apply(number_at, packet, |key, sample, first, number| {
            key.encrypt_in_place(sample, first, number)
        })
    }

    pub fn show(&self, number_at: usize, packet: &mut [u8]) -> bool {
        self.apply(number_at, packet, |key, sample, first, number| {
            key.decrypt_in_place(sample, first, number)
        })
    }

    fn apply(
        &self,
        number_at: usize,
        packet: &mut [u8],
        with: impl FnOnce(
            &dyn quic::HeaderProtectionKey,
            &[u8],
            &mut u8,
            &mut [u8],
        ) -> Result<(), rustls::Error>,
    ) -> bool {
        let Some(key) = self.0.as_deref() else {
            return false;
        };
        // The first byte, the rest of the header, a number of up to four bytes, and the sample.
        let Some((first, rest)) = packet.split_first_mut() else {
            return false;
        };
        let Some((_, rest)) = number_at
            .checked_sub(1)
            .and_then(|at| rest.split_at_mut_checked(at))
        else {
            return false;
        };
        let Some((number, rest)) = rest.split_at_mut_checked(4) else {
            return false;
        };
        let Some(sample) = rest.get(..key.sample_len()) else {
            return false;
        };
        with(key, sample, first, number).is_ok()
    }
}

/// Does nothing, for what a call alone costs.
pub fn nothing(value: u64) -> u64 {
    value
}
