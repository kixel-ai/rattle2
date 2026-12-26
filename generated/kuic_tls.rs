//! The two translated test programs use the same typed provider as native Rattle.
//! Only this test adapter puts its objects into mir2rs's table.

use rattle_native::{provider as crypto, tls};
use stand_ins::provider::{self, HeaderKey, Level, PacketKey, Packets, RetryCheck, Session};

struct Header(tls::HeaderKey);

impl HeaderKey for Header {
    fn sample_len(&self) -> u8 {
        self.0.sample_len()
    }

    fn mask(&self, number_at: usize, packet: &mut [u8], hides: bool) {
        assert!(if hides {
            self.0.hide(number_at, packet)
        } else {
            self.0.show(number_at, packet)
        });
    }
}

struct Key(tls::PacketKey);

impl PacketKey for Key {
    fn tag_len(&self) -> u8 {
        self.0.tag_len()
    }

    fn seal(&self, path: u32, number: u64, packet: &mut [u8], header_len: usize) {
        assert!(self.0.seal(path, number, packet, header_len));
    }

    fn open(&self, path: u32, number: u64, packet: &mut [u8], header_len: usize) -> Option<usize> {
        let (header, payload) = packet.split_at_mut_checked(header_len)?;
        let mut len = 0;
        self.0
            .open(path, number, header, payload, &mut len)
            .then_some(len)
    }
}

fn packets(mut keys: tls::Level) -> Packets {
    let seal = keys.seal_key();
    let open = keys.open_key();
    assert_ne!(seal.tag_len(), 0);
    assert_ne!(open.tag_len(), 0);
    Packets {
        seals: seal.confidentiality_limit(),
        failures: open.integrity_limit(),
        seal: Box::new(Key(seal)),
        open: Box::new(Key(open)),
    }
}

pub fn level(mut keys: tls::Level) -> Level {
    let hide = keys.hide_key();
    let show = keys.show_key();
    assert_ne!(hide.sample_len(), 0);
    assert_ne!(show.sample_len(), 0);
    Level {
        hide: Box::new(Header(hide)),
        show: Box::new(Header(show)),
        packets: packets(keys),
    }
}

struct Tls {
    tls: tls::Session,
    multipath: bool,
}

impl Session for Tls {
    fn initial_keys(&mut self, dst_cid: &[u8], is_server: bool) -> Level {
        level(tls::Level::initial(dst_cid, is_server))
    }

    fn next_keys(&mut self) -> Packets {
        packets(self.tls.next_keys())
    }

    fn read(&mut self, space: u8, bytes: &[u8]) -> Result<bool, (u64, String)> {
        match self.tls.read_hs(space, bytes) {
            0 => Ok(false),
            1 => Ok(true),
            code => Err((code, "TLS handshake rejected".into())),
        }
    }

    fn write(&mut self, out: &mut Vec<u8>) -> Option<Level> {
        let change = self.tls.write();
        out.extend_from_slice(self.tls.flight());
        (change != tls::SAME_KEYS).then(|| level(self.tls.take_keys()))
    }

    fn is_handshaking(&self) -> bool {
        !self.tls.is_done()
    }

    fn params(&self) -> Option<Vec<u8>> {
        self.tls
            .has_params()
            .then(|| self.tls.peer_params().to_vec())
    }

    fn multipath(&self) -> bool {
        self.multipath
    }

    fn retry_check(&self) -> RetryCheck {
        crypto::is_retry
    }

    fn confirmed(&mut self) {
        assert!(self.tls.confirm());
    }
}

pub fn session(identity: &tls::Identity, server: bool, says: &[u8], multipath: bool) -> u64 {
    let tls = if server {
        tls::Session::server(identity, says)
    } else {
        tls::Session::client(identity, says)
    };
    provider::add_session(Box::new(Tls { tls, multipath }))
}

pub fn source() -> u64 {
    provider::add_random(|high| {
        loop {
            if let Some(value) = crypto::draw(high).expect("system randomness") {
                break value;
            }
        }
    })
}
