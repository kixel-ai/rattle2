//! RFC 9001 Appendix A and the operations that kuic asks of its rustls provider.
use super::{Clause, check, guarded::Guarded};
use rattle_native::{
    provider::*,
    tls::{DATA_KEYS, Identity, Level, Session},
};
use rustls::crypto::{cipher::Iv, tls13};

pub const TRIED: &[&str] = &[
    "native_crypto::foreign::read_hs",
    "native_crypto::foreign::live",
    "native_crypto::foreign::has_params",
    "native_crypto::foreign::confirm",
    "native_crypto::foreign::next_keys",
    "native_crypto::foreign::initial",
    "native_crypto::foreign::seals",
    "native_crypto::foreign::failures",
    "native_crypto::foreign::keeper",
    "native_crypto::foreign::ready",
    "native_crypto::foreign::sign",
    "native_crypto::foreign::seal_token",
    "native_crypto::foreign::open_token",
    "native_crypto::foreign::is_fresh",
    "native_crypto::foreign::retry_tag",
    "native_crypto::foreign::is_retry",
    "native_crypto::foreign::is_same",
    "native_crypto::foreign::random",
    "native_crypto::foreign::impl-Drop-for-Keeper::drop",
];

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

const DST: [u8; 8] = 0x8394c8f03e515708u64.to_be_bytes();

#[test]
fn rfc9001_initials() {
    {
        let mut plain = hex(
            "c300000001088394c8f03e5157080000449e00000002060040f1010000ed0303\
            ebf8fa56f12939b9584a3896472ec40bb863cfd3e86804fe3a47f06a2b69484c\
            00000413011302010000c000000010000e00000b6578616d706c652e636f6dff\
            01000100000a00080006001d0017001800100007000504616c706e0005000501\
            00000000003300260024001d00209370b2c9caa47fbabaf4559fedba753de171\
            fa71f50f1ce15d43e994ec74d748002b0003020304000d0010000e0403050306\
            030203080408050806002d00020101001c00024001003900320408ffffffffff\
            ffffff05048000ffff07048000ffff0801100104800075300901100f088394c8\
            f03e51570806048000ffff",
        );
        plain.resize(1200, 0);
        let expected = hex(
            "c000000001088394c8f03e5157080000449e7b9aec34d1b1c98dd7689fb8ec11\
            d242b123dc9b",
        );
        let tag = hex("e221af44860018ab0856972e194cd934");
        initial(false, 2, 22, &plain, &expected, &tag);
    }
    {
        let mut plain = hex(
            "c1000000010008f067a5502a4262b5004075000102000000000600405a020000\
            560303eefce7f7b37ba1d1632e96677825ddf73988cfc79825df566dc5430b9a\
            045a1200130100002e00330024001d00209d3c940d89690b84d08a60993c144e\
            ca684d1081287c834d5311bcf32bb9da1a002b00020304",
        );
        plain.resize(135, 0);
        let expected = hex(
            "cf000000010008f067a5502a4262b5004075c0d95a482cd0991cd25b0aac406a\
            5816b6394100",
        );
        let tag = hex("3d20398c276456cbc42158407dd074ee");
        initial(true, 1, 20, &plain, &expected, &tag);
    }
}

fn initial(server: bool, number: u64, header: usize, plain: &[u8], prefix: &[u8], tag: &[u8]) {
    let mut packet = Guarded::new(plain);
    let mut sender = Level::initial(&DST, server);
    let mut peer = Level::initial(&DST, !server);
    let seal = sender.seal_key();
    let open = peer.open_key();
    assert_eq!(seal.confidentiality_limit(), 1 << 23);
    assert_eq!(open.integrity_limit(), 1 << 52);
    assert!(seal.seal(0, number, &mut packet, header));
    assert!(sender.hide_key().hide(18, &mut packet));
    assert!(packet.starts_with(prefix) && packet.ends_with(tag));
    assert!(peer.show_key().show(18, &mut packet));
    let (aad, body) = packet.split_at_mut(header);
    let mut len = usize::MAX;
    let wrong = Level::initial(b"wrong", !server).open_key();
    assert!(!wrong.open(0, number, aad, &mut body.to_vec(), &mut len));
    assert!(open.open(0, number, aad, body, &mut len));
    assert_eq!(&body[..len], &plain[header..plain.len() - 16]);
    assert_eq!(sender.seal_key().tag_len(), 0);
    assert_eq!(Level::initial(&[0; 21], server).seal_key().tag_len(), 0);
}

#[test]
fn rfc9001_retry() {
    let mut packet = Guarded::new(&hex(
        "ff000000010008f067a5502a4262b5746f6b656e04a265ba2eff4d829058fb3f0f2496ba",
    ));
    let (text, tag) = packet.split_last_chunk::<16>().unwrap();
    let mut expected = [0; 16];
    assert!(retry_tag(&DST, text, &mut expected));
    assert!(is_same(&expected, tag));
    assert!(is_retry(&DST, &packet));
    assert!(!is_retry(b"other", &packet));
    assert!(!is_retry(&DST, &packet[..15]));
    assert!(!retry_tag(&DST, text, &mut expected[..15]));
    for at in 0..packet.len() {
        packet[at] ^= 1;
        assert!(!is_retry(&DST, &packet));
        packet[at] ^= 1;
    }
}

#[test]
fn token_and_reset_match_kuic_provider() {
    // kuic/src/crypto/provider.rs and config/endpoint.rs use rustls's suite
    // expanders, whereas the adapter calls rind's HKDF and AEAD directly.
    let provider = rind_rustls::default_provider();
    let suite = |id| {
        provider
            .cipher_suites
            .iter()
            .find(|s| s.suite() == id)
            .unwrap()
            .tls13()
            .unwrap()
    };
    let hkdf = suite(rustls::CipherSuite::TLS13_AES_128_GCM_SHA256).hkdf_provider;
    let aead = suite(rustls::CipherSuite::TLS13_AES_256_GCM_SHA384)
        .quic
        .unwrap();
    let master = [4; 64];
    let reset = [5; 32];
    let nonce = [8; 16];
    let keeper = Keeper::new(&master, &reset, 1);
    assert!(keeper.ready());
    let prk = hkdf.extract_from_secret(None, &master);
    let key = aead.packet_key(tls13::expand::<_, 32>(&*prk, &[&nonce]), Iv::from([0; 12]));
    // kuic validation payload: type, IPv4 tag, IP, issued seconds.
    let plain = hex("01007f000001000000006553f100");
    let mut reference = plain.clone();
    let tag = key.encrypt_in_place(0, &[], &mut reference).unwrap();
    reference.extend_from_slice(tag.as_ref());
    let mut bytes = Guarded::new(&[&plain[..], &[0; 16]].concat());
    assert!(keeper.seal_token(&nonce, &mut bytes));
    assert_eq!(&*bytes, &reference);
    for end in 0..bytes.len() {
        assert!(!keeper.open_token(&nonce, &mut Guarded::new(&bytes[..end])));
    }
    let other = Keeper::new(&[3; 64], &reset, 1);
    assert!(!other.open_token(&nonce, &mut bytes.to_vec()));
    assert!(!keeper.open_token(&[7; 16], &mut bytes.to_vec()));
    assert!(keeper.open_token(&nonce, &mut bytes));
    assert_eq!(&bytes[..plain.len()], &plain);
    let mut sig = [0; 32];
    assert!(keeper.sign(&DST, &mut sig));
    let key = hkdf
        .extract_from_secret(None, &reset)
        .expand_block(&[b"moq-quic reset key"]);
    let key = rind::hmac::Key::new(&rind::hmac::HMAC_SHA256, key.as_ref());
    rind::hmac::verify(&key, &DST, &sig).unwrap();
    let none = Keeper::new(&[], &reset, 1);
    assert!(!none.ready() && !none.sign(&DST, &mut sig));
    assert!(!none.seal_token(&nonce, &mut bytes));
    for len in [0, 15, 17, 31] {
        assert!(!keeper.sign(&DST, &mut Guarded::new(&vec![0; len])));
        assert!(!keeper.seal_token(&vec![0; len], &mut bytes));
    }
}

#[test]
fn freshness_does_not_evict_a_live_nonce() {
    let mut keeper = Keeper::new(&[1; 64], &[2; 32], 1);
    assert!(!keeper.is_fresh(0, 10, 5, 9));
    assert!(!keeper.is_fresh(0, 10, u64::MAX, 10));
    assert!(keeper.is_fresh(0, 10, 5, 15));
    assert!(!keeper.is_fresh(0, 10, 5, 15));
    assert!(!keeper.is_fresh(1, 10, 5, 15));
    assert!(!keeper.is_fresh(0, 10, 5, 16));
    assert!(keeper.is_fresh(1, 16, 5, 16));
    assert!(!keeper.is_fresh(0, 10, 5, 15));
}

#[test]
fn tls_rejects_missing_keys_and_wrong_spaces() {
    let identity = Identity::new();
    let mut client = Session::client(&identity, b"client");
    let mut server = Session::server(&identity, b"server");
    assert!(client.live() && !client.confirm());
    assert!(!server.has_params());
    assert_eq!(client.next_keys().seal_key().tag_len(), 0);
    client.write();
    assert_eq!(server.read_hs(DATA_KEYS, client.flight()), 0x10a);
    assert!(!server.live());
    assert_eq!(server.take_keys().open_key().tag_len(), 0);
}

#[test]
fn random_is_bounded() {
    let mut calls = Vec::new();
    for high in [0, 1, 7, 10, 1 << 63, u64::MAX] {
        let mut out = u64::MAX;
        let ok = random(high, &mut out);
        if high == 0 || high == u64::MAX {
            assert!(ok);
        }
        calls.push((high, ok, out));
    }
    check::<(u64, bool, u64)>(
        "native_crypto::foreign::random",
        &[Clause {
            text: "result ≡ true → out.new ≤ high",
            holds: |&(high, ok, out)| !ok || out <= high,
        }],
        &[Clause {
            text: "out.new < high",
            holds: |&(high, _, out)| out < high,
        }],
        &calls,
    );
    for name in TRIED.iter().filter(|n| !n.ends_with("::random")) {
        check::<()>(name, &[], &[], &[]);
    }
}
