//! What `kuic`'s files take from the rest of it.

use crate::Duration;

pub(crate) const INITIAL_MTU: u16 = 1200;
pub(crate) const LOC_CID_COUNT: u64 = 8;
pub(crate) const MAX_CID_SIZE: usize = 20;
pub(crate) const MAX_STREAM_COUNT: u64 = 1 << 60;
pub(crate) const MAX_UDP_PAYLOAD: u16 = 65527;
pub(crate) const MIN_INITIAL_SIZE: u16 = 1200;
pub(crate) const RESET_TOKEN_SIZE: usize = 16;
pub(crate) const UNIX_EPOCH: crate::Wall = crate::Wall::UNIX_EPOCH;
pub(crate) const TIMER_GRANULARITY: Duration = Duration::from_millis(1);

/// Times as nanoseconds, which moq's `kio` keeps to itself.
pub(crate) fn instant(nanos: u64) -> crate::Instant {
    let origin = crate::Instant::ZERO;
    origin.checked_add(Duration::from_nanos(nanos)).unwrap()
}

pub(crate) fn nanos(at: crate::Instant) -> u64 {
    duration_nanos(at.duration_since(crate::Instant::ZERO))
}

pub(crate) fn duration_nanos(it: Duration) -> u64 {
    it.as_nanos().try_into().unwrap()
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub(crate) enum Side {
    Client,
    Server,
}

impl Side {
    pub(crate) fn is_server(self) -> bool {
        self == Self::Server
    }
}

pub(crate) struct Version;

impl Version {
    pub(crate) fn from_wire(version: u32) -> Option<Self> {
        (version == 1).then_some(Self)
    }
}

#[derive(Debug)]
pub(crate) enum ConfigError {
    Limits(#[expect(dead_code, reason = "`kuic` prints it")] crate::LimitsError),
    IdleTimeout,
    MaxAckDelay,
}

impl From<crate::LimitsError> for ConfigError {
    fn from(error: crate::LimitsError) -> Self {
        Self::Limits(error)
    }
}

/// Gives the bytes that a script picked, and then 0.
pub(crate) mod entropy {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::convert::Infallible;

    thread_local! {
        static NEXT: RefCell<VecDeque<u8>> = const { RefCell::new(VecDeque::new()) };
    }

    pub(crate) struct Picked;

    pub(crate) fn rng() -> Picked {
        Picked
    }

    pub(crate) fn pick(bytes: &[u8]) {
        NEXT.with_borrow_mut(|next| {
            next.clear();
            next.extend(bytes);
        });
    }

    impl rand::TryRng for Picked {
        type Error = Infallible;

        fn try_next_u32(&mut self) -> Result<u32, Infallible> {
            let mut bytes = [0; 4];
            self.try_fill_bytes(&mut bytes)?;
            Ok(u32::from_le_bytes(bytes))
        }

        fn try_next_u64(&mut self) -> Result<u64, Infallible> {
            let mut bytes = [0; 8];
            self.try_fill_bytes(&mut bytes)?;
            Ok(u64::from_le_bytes(bytes))
        }

        fn try_fill_bytes(&mut self, out: &mut [u8]) -> Result<(), Infallible> {
            NEXT.with_borrow_mut(|next| out.fill_with(|| next.pop_front().unwrap_or(0)));
            Ok(())
        }
    }
}

/// The traits that `kuic` has for a crypto provider.
pub(crate) mod crypto {
    use bytes::BytesMut;

    pub(crate) const MAX_HMAC_LEN: usize = 64;

    pub(crate) trait HmacKey {
        fn sign(&self, data: &[u8], signature_out: &mut [u8]);
        fn signature_len(&self) -> usize;
    }

    pub(crate) trait HandshakeTokenKey {
        fn aead_from_hkdf(&self, random_bytes: &[u8]) -> Box<dyn AeadKey>;
    }

    pub(crate) trait AeadKey {
        fn seal(&self, data: &mut Vec<u8>, additional_data: &[u8]) -> Result<(), CryptoError>;
        fn open<'a>(
            &self,
            data: &'a mut [u8],
            additional_data: &[u8],
        ) -> Result<&'a mut [u8], CryptoError>;
    }

    pub(crate) trait HeaderKey: Send + Sync {
        fn decrypt(&self, pn_offset: usize, packet: &mut [u8]);
        fn encrypt(&self, pn_offset: usize, packet: &mut [u8]);
        fn sample_size(&self) -> usize;
    }

    pub(crate) trait PacketKey: Send + Sync {
        fn encrypt(&self, path: crate::path::Id, packet: u64, buf: &mut [u8], header_len: usize);
        fn decrypt(
            &self,
            path: crate::path::Id,
            packet: u64,
            header: &[u8],
            payload: &mut BytesMut,
        ) -> Result<(), CryptoError>;
        fn tag_len(&self) -> usize;
        fn confidentiality_limit(&self) -> u64;
    }

    pub(crate) struct KeyPair<T> {
        pub(crate) local: T,
        pub(crate) remote: T,
    }

    pub(crate) struct Keys {
        pub(crate) header: KeyPair<Box<dyn HeaderKey>>,
        pub(crate) packet: KeyPair<Box<dyn PacketKey>>,
    }

    #[derive(Debug)]
    pub(crate) struct CryptoError;
}

pub(crate) mod config {
    pub(crate) mod endpoint {
        pub(crate) struct Resolved {
            pub(crate) max_udp_payload_size: crate::VarInt,
            pub(crate) grease_quic_bit: bool,
        }
    }
}

pub(crate) mod server {
    use crate::Duration;
    use crate::crypto::HandshakeTokenKey;
    use crate::token::TokenLog;
    use std::sync::Arc;

    pub(crate) struct ValidationToken {
        pub(crate) lifetime: Duration,
        pub(crate) log: Arc<dyn TokenLog>,
    }

    pub(crate) struct Config {
        pub(crate) token_key: Option<Arc<dyn HandshakeTokenKey>>,
        pub(crate) retry_token_lifetime: Duration,
        pub(crate) validation_token: ValidationToken,
        pub(crate) migration: bool,
    }
}
