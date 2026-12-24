//! What `kuic`'s files take from the rest of it.

pub(crate) const INITIAL_MTU: u16 = 1200;
pub(crate) const MAX_CID_SIZE: usize = 20;
pub(crate) const MAX_STREAM_COUNT: u64 = 1 << 60;
pub(crate) const RESET_TOKEN_SIZE: usize = 16;
pub(crate) const UNIX_EPOCH: crate::Wall = crate::Wall::UNIX_EPOCH;

/// Times as nanoseconds, which moq's `kio` keeps to itself.
pub(crate) fn instant(nanos: u64) -> crate::Instant {
    let origin = crate::Instant::ZERO;
    origin
        .checked_add(crate::Duration::from_nanos(nanos))
        .unwrap()
}

pub(crate) fn nanos(at: crate::Instant) -> u64 {
    at.duration_since(crate::Instant::ZERO)
        .as_nanos()
        .try_into()
        .unwrap()
}

pub(crate) fn wall(nanos: u64) -> crate::Wall {
    UNIX_EPOCH
        .checked_add(crate::Duration::from_nanos(nanos))
        .unwrap()
}

pub(crate) fn wall_nanos(at: crate::Wall) -> u64 {
    at.saturating_duration_since(UNIX_EPOCH)
        .as_nanos()
        .try_into()
        .unwrap()
}

#[derive(Debug)]
pub(crate) enum ConfigError {
    Limits(crate::LimitsError),
    IdleTimeout,
    MaxAckDelay,
}

impl From<crate::LimitsError> for ConfigError {
    fn from(error: crate::LimitsError) -> Self {
        Self::Limits(error)
    }
}

pub(crate) struct TransportError;

impl TransportError {
    #[expect(non_snake_case, reason = "kuic names it so")]
    pub(crate) fn PROTOCOL_VIOLATION(_: &str) -> Self {
        Self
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

pub(crate) mod frame {
    use crate::{ConnectionId, ResetToken};

    #[derive(Debug, Copy, Clone)]
    pub(crate) struct NewConnectionId {
        pub(crate) sequence: u64,
        pub(crate) retire_prior_to: u64,
        pub(crate) id: ConnectionId,
        pub(crate) reset_token: ResetToken,
    }
}

pub(crate) mod packet {
    #[derive(Debug)]
    pub(crate) struct PartialDecode;

    impl PartialDecode {
        pub(crate) fn detach(&mut self) {}
    }

    pub(crate) struct InitialHeader {
        pub(crate) dst_cid: crate::ConnectionId,
        pub(crate) token: bytes::Bytes,
    }
}

pub(crate) mod path {
    #[derive(Debug, Copy, Clone, Default, Eq, PartialEq)]
    pub(crate) struct Id;
}

/// The traits that `kuic` has for a crypto provider.
pub(crate) mod crypto {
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

    #[derive(Debug)]
    pub(crate) struct CryptoError;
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
    }
}

/// `kuic`'s settings also pick a congestion controller.
pub(crate) mod congestion {
    pub(crate) trait Factory {}

    pub(crate) mod bbr3 {
        pub(crate) struct Config;

        impl Config {
            pub(crate) fn kbr() -> Self {
                Self
            }
        }

        impl super::Factory for Config {}
    }
}
