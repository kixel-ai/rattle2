//! What `kuic`'s files take from the rest of it. Those that only make an endpoint's own parameters are never called.

pub(crate) type Instant = std::time::Instant;

pub(crate) const LOC_CID_COUNT: u64 = 8;
pub(crate) const MAX_CID_SIZE: usize = 20;
pub(crate) const MAX_STREAM_COUNT: u64 = 1 << 60;
pub(crate) const RESET_TOKEN_SIZE: usize = 16;
pub(crate) const TIMER_GRANULARITY: std::time::Duration = std::time::Duration::from_millis(1);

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

/// `kuic` compares two of them in constant time, which its crypto provider has to do for the port too.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub(crate) struct ResetToken([u8; RESET_TOKEN_SIZE]);

impl From<[u8; RESET_TOKEN_SIZE]> for ResetToken {
    fn from(x: [u8; RESET_TOKEN_SIZE]) -> Self {
        Self(x)
    }
}

impl std::ops::Deref for ResetToken {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}

pub(crate) mod crypto {
    pub(crate) trait HeaderKey {
        fn decrypt(&self, pn_offset: usize, packet: &mut [u8]);
        fn encrypt(&self, pn_offset: usize, packet: &mut [u8]);
        fn sample_size(&self) -> usize;
    }

    pub(crate) trait PacketKey {
        fn encrypt(&self, path: crate::path::Id, packet: u64, buf: &mut [u8], header_len: usize);
    }
}

pub(crate) mod cid_generator {
    pub(crate) trait ConnectionIdGenerator {
        fn cid_len(&self) -> usize;
    }
}

pub(crate) mod cid_queue {
    pub(crate) struct CidQueue;

    impl CidQueue {
        pub(crate) const LEN: usize = 5;
    }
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
    pub(crate) struct Config {
        pub(crate) migration: bool,
    }
}

pub(crate) mod transport {
    use crate::VarInt;
    use std::num::{NonZeroU8, NonZeroU32};

    #[derive(Copy, Clone)]
    #[expect(dead_code, reason = "nothing makes one")]
    pub(crate) enum AddressDiscovery {
        Off,
        Auto,
        Send,
        Receive,
        Both,
    }

    pub(crate) struct Datagram {
        pub(crate) receive_buffer: Option<usize>,
    }

    pub(crate) struct Config {
        pub(crate) datagram: Datagram,
        pub(crate) reset_stream_at: bool,
        pub(crate) address_discovery: AddressDiscovery,
        pub(crate) max_paths: Option<NonZeroU8>,
        pub(crate) receive_timestamps: Option<NonZeroU32>,
        pub(crate) number: VarInt,
    }

    impl Config {
        pub(crate) fn max_streams(&self) -> VarInt {
            self.number
        }

        pub(crate) fn receive_window(&self) -> VarInt {
            self.number
        }

        pub(crate) fn stream_receive_window(&self) -> VarInt {
            self.number
        }

        pub(crate) fn max_idle_timeout(&self) -> Option<VarInt> {
            Some(self.number)
        }

        pub(crate) fn max_ack_delay_millis(&self) -> VarInt {
            self.number
        }
    }
}
