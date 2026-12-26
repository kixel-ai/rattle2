//! The Rust, on a real handshake and its keys.

use rattle_native::tls::{
    DATA_KEYS, HANDSHAKE_KEYS, HeaderKey, Identity, PacketKey, SAME_KEYS, Session,
};

use crate::guarded::Guarded;
use crate::{Clause, check};

pub const TRIED: &[&str] = &[
    "native_crypto::foreign::new_identity",
    "native_crypto::foreign::client",
    "native_crypto::foreign::server",
    "native_crypto::foreign::read",
    "native_crypto::foreign::write",
    "native_crypto::foreign::flight",
    "native_crypto::foreign::is_done",
    "native_crypto::foreign::peer_params",
    "native_crypto::foreign::take_keys",
    "native_crypto::foreign::impl-Drop-for-Level::drop",
    "native_crypto::foreign::seal_key",
    "native_crypto::foreign::open_key",
    "native_crypto::foreign::hide_key",
    "native_crypto::foreign::show_key",
    "native_crypto::foreign::tag_len",
    "native_crypto::foreign::seal",
    "native_crypto::foreign::open",
    "native_crypto::foreign::sample_len",
    "native_crypto::foreign::hide",
    "native_crypto::foreign::show",
    "native_crypto::foreign::impl-Drop-for-Identity::drop",
    "native_crypto::foreign::impl-Drop-for-Session::drop",
    "native_crypto::foreign::impl-Drop-for-PacketKey::drop",
    "native_crypto::foreign::impl-Drop-for-HeaderKey::drop",
];

const TAG: usize = 16;
const HEADER: usize = 10;

#[derive(Debug)]
struct Opened {
    payload: usize,
    result: bool,
    plain_len: usize,
}

const OPEN: &[Clause<Opened>] = &[Clause {
    text: "plain_len.new ≤ length payload.new",
    holds: |it| it.plain_len <= it.payload,
}];
const FALSE_OF_OPEN: &[Clause<Opened>] = &[
    Clause {
        text: "plain_len.new + 16 ≡ length payload.new",
        holds: |it| it.plain_len + TAG == it.payload,
    },
    Clause {
        text: "result ≡ true",
        holds: |it| it.result,
    },
    Clause {
        text: "0 < plain_len.new",
        holds: |it| it.plain_len > 0,
    },
    Clause {
        text: "result ≡ true → 0 < plain_len.new",
        holds: |it| !it.result || it.plain_len > 0,
    },
];

/// Passes on all that this side can write now, with the keys that it has.
fn pass(from: &mut Session, keys: &mut u8, to: &mut Session) -> bool {
    loop {
        let change = from.write();
        if !from.flight().is_empty() && !to.read(*keys, from.flight()) {
            return false;
        }
        if change == SAME_KEYS {
            return true;
        }
        *keys = change;
    }
}

fn shake(identity: &Identity) -> (rattle_native::tls::Level, rattle_native::tls::Level) {
    let (mut client, mut server) = (
        Session::client(identity, b"client"),
        Session::server(identity, b"server"),
    );
    assert!(!client.is_done() && client.peer_params().is_empty());
    let mut keys = (SAME_KEYS, SAME_KEYS);
    for _ in 0..3 {
        assert!(pass(&mut client, &mut keys.0, &mut server));
        assert!(pass(&mut server, &mut keys.1, &mut client));
    }
    assert_eq!(keys, (DATA_KEYS, DATA_KEYS));
    assert!(client.is_done() && server.is_done());
    assert_eq!(
        (client.peer_params(), server.peer_params()),
        (&b"server"[..], &b"client"[..])
    );
    (client.take_keys(), server.take_keys())
}

/// Opens a copy of the payload, and notes what the contract is about.
fn open(
    calls: &mut Vec<Opened>,
    key: &PacketKey,
    number: u64,
    header: &[u8],
    payload: &[u8],
) -> Option<Vec<u8>> {
    let mut payload = Guarded::new(payload);
    // What was in there before mustn't matter.
    let mut plain_len = usize::MAX;
    let result = key.open(0, number, header, &mut payload, &mut plain_len);
    calls.push(Opened {
        payload: payload.len(),
        result,
        plain_len,
    });
    result.then(|| payload[..plain_len].to_vec())
}

fn sealed(key: &PacketKey, number: u64, plain: &[u8]) -> Vec<u8> {
    let mut packet = Guarded::new(&[&[7; HEADER], plain, &[0; TAG]].concat());
    assert!(key.seal(0, number, &mut packet, HEADER));
    packet.to_vec()
}

#[test]
fn contracts_hold() {
    let mut calls = Vec::new();
    let identity = Identity::new();
    let (mut client, mut server) = shake(&identity);
    let (seal, opener, other) = (client.seal_key(), server.open_key(), client.open_key());
    assert_eq!(usize::from(seal.tag_len()), TAG);

    for len in [0, 1, 3, 15, 16, 17, 1174, 70_000] {
        let plain: Vec<u8> = (0..len).map(|at| (at % 251) as u8).collect();
        let packet = sealed(&seal, len as u64, &plain);
        let (header, payload) = packet.split_at(HEADER);
        assert!(len < 16 || payload[..len] != plain);
        assert_eq!(
            open(&mut calls, &opener, len as u64, header, payload),
            Some(plain)
        );
        // Another number, header, key or tag, or a part of it.
        assert_eq!(
            open(&mut calls, &opener, len as u64 + 1, header, payload),
            None
        );
        assert_eq!(
            open(&mut calls, &opener, len as u64, &header[1..], payload),
            None
        );
        assert_eq!(open(&mut calls, &other, len as u64, header, payload), None);
        for at in [0, payload.len() - 1] {
            let mut forged = payload.to_vec();
            forged[at] ^= 1;
            assert_eq!(open(&mut calls, &opener, len as u64, header, &forged), None);
        }
        assert_eq!(
            open(&mut calls, &opener, len as u64, header, &payload[1..]),
            None
        );
    }
    for len in 0..TAG {
        assert_eq!(open(&mut calls, &opener, 0, &[], &vec![0; len]), None);
    }

    // A second one has no keys left to give, and then each function refuses.
    let none = client.seal_key();
    assert_eq!((none.tag_len(), server.open_key().tag_len()), (0, 0));
    assert_eq!(open(&mut calls, &none, 0, &[1], &[0; 32]), None);

    check("native_crypto::foreign::open", OPEN, FALSE_OF_OPEN, &calls);
    for name in TRIED.iter().filter(|name| !name.ends_with("::open")) {
        check::<()>(name, &[], &[], &[]);
    }
}

#[test]
fn a_confirmed_server_rejects_later_reads() {
    let identity = Identity::new();
    let (mut client, mut server) = (
        Session::client(&identity, b"client"),
        Session::server(&identity, b"server"),
    );
    let mut keys = (SAME_KEYS, SAME_KEYS);
    for _ in 0..3 {
        assert!(pass(&mut client, &mut keys.0, &mut server));
        assert!(pass(&mut server, &mut keys.1, &mut client));
    }
    assert!(server.is_done());
    assert!(server.confirm());
    assert!(server.live());
    assert_eq!(server.read_hs(DATA_KEYS, &[]), 0x10a);
    assert!(!server.live());
}

/// What can't be sealed is wiped, and never sent in the clear.
#[test]
fn seal_refuses_bad_lengths() {
    let identity = Identity::new();
    let (mut client, _server) = shake(&identity);
    let (key, none) = (client.seal_key(), client.seal_key());
    for (len, header_len) in [
        (0, 0),
        (0, 1),
        (15, 0),
        (26, 11),
        (30, 15),
        (30, 30),
        (30, 31),
        (30, usize::MAX),
    ] {
        let mut packet = Guarded::new(&vec![5; len]);
        assert!(!key.seal(0, 0, &mut packet, header_len));
        let at = header_len.min(len);
        assert!(
            packet[..at].iter().all(|&byte| byte == 5)
                && packet[at..].iter().all(|&byte| byte == 0)
        );
    }
    let mut packet = Guarded::new(&[5; 40]);
    assert!(!none.seal(0, 0, &mut packet, 10));
    assert_eq!(packet[..], [[5; 10], [0; 10], [0; 10], [0; 10]].concat());
    // Every number and path is safe to pass. Not to use one twice is up to the caller.
    for (path, number) in [(0, u64::MAX), (u32::MAX, 0), (u32::MAX, u64::MAX)] {
        key.seal(path, number, &mut packet, 10);
    }
}

#[test]
fn header_keys_refuse_bad_lengths() {
    let identity = Identity::new();
    let (mut client, mut server) = shake(&identity);
    let (hide, show): (HeaderKey, HeaderKey) = (client.hide_key(), server.show_key());
    let none = client.hide_key();
    let sample = usize::from(hide.sample_len());
    assert_eq!((sample, none.sample_len()), (16, 0));
    let plain: Vec<u8> = (0..40).collect();
    let mut is_hidden = false;
    for number_at in [0, 1, 9, 19, 20, 21, 36, 40, 41, usize::MAX - 4, usize::MAX] {
        let mut packet = Guarded::new(&plain);
        let fits = (1..=plain.len() - 4 - sample).contains(&number_at);
        assert_eq!(hide.hide(number_at, &mut packet), fits, "{number_at}");
        // A mask of 13 bits can be zero, though not each time.
        is_hidden |= packet[..] != plain[..];
        assert!(fits || packet[..] == plain[..]);
        assert_eq!(show.show(number_at, &mut packet), fits);
        assert_eq!(packet[..], plain[..]);
        assert!(!none.hide(number_at, &mut packet) && !none.show(number_at, &mut packet));
        assert_eq!(packet[..], plain[..]);
    }
    assert!(is_hidden);
    for len in 0..=4 + sample {
        let mut packet = Guarded::new(&plain[..len]);
        assert!(!hide.hide(1, &mut packet) && packet[..] == plain[..len]);
    }
}

/// Bytes that no peer should send fail the session for good, and nothing after that panics.
#[test]
fn a_session_fails_for_good() {
    let identity = Identity::new();
    let refuses = |mut session: Session| {
        for keys in [SAME_KEYS, HANDSHAKE_KEYS, DATA_KEYS] {
            assert!(!session.read(keys, b"x"));
        }
        assert_eq!(session.write(), SAME_KEYS);
        assert!(
            session.flight().is_empty() && session.peer_params().is_empty() && !session.is_done()
        );
        let mut session = session.take_keys();
        assert_eq!(
            (session.seal_key().tag_len(), session.open_key().tag_len()),
            (0, 0)
        );
        assert_eq!(
            (
                session.hide_key().sample_len(),
                session.show_key().sample_len()
            ),
            (0, 0)
        );
    };
    let mut hello = Session::client(&identity, &[]);
    assert_eq!(hello.write(), SAME_KEYS);
    let hello = hello.flight().to_vec();
    for (keys, bytes) in [
        (SAME_KEYS, &[0; 100][..]),
        (SAME_KEYS, &[255; 70_000]),
        (3, &hello),
        (255, &hello),
    ] {
        let mut server = Session::server(&identity, &[]);
        assert!(!server.read(keys, bytes), "{keys}");
        refuses(server);
    }
    // Each byte of a client's first message that is changed, or missing.
    for at in 0..hello.len() {
        let mut changed = hello.clone();
        changed[at] ^= 0x80;
        for bytes in [&changed[..], &hello[..at]] {
            let mut server = Session::server(&identity, &[]);
            if server.read(SAME_KEYS, bytes) {
                server.write();
            } else {
                refuses(server);
            }
        }
    }
    // Another server than the one that the client trusts.
    let (mut client, mut server) = (
        Session::client(&identity, &[]),
        Session::server(&Identity::new(), &[]),
    );
    let mut keys = (SAME_KEYS, SAME_KEYS);
    assert!(pass(&mut client, &mut keys.0, &mut server));
    assert!(!pass(&mut server, &mut keys.1, &mut client));
    refuses(client);
}

/// Each type is `Sync` in Rattle too, so many threads may share a key, and an identity.
#[test]
fn threads_share_keys() {
    let identity = Identity::new();
    let (mut client, mut server) = shake(&identity);
    let (seal, opener) = (client.seal_key(), server.open_key());
    let (hide, show) = (client.hide_key(), server.show_key());
    std::thread::scope(|scope| {
        for thread in 0..8u64 {
            let (identity, seal, opener, hide, show) = (&identity, &seal, &opener, &hide, &show);
            scope.spawn(move || {
                for at in 0..500 {
                    let plain = [(thread * 31 + at) as u8; 100];
                    let mut packet = sealed(seal, thread * 1000 + at, &plain);
                    assert!(hide.hide(9, &mut packet) && show.show(9, &mut packet));
                    let (header, payload) = packet.split_at(HEADER);
                    let opened = open(&mut Vec::new(), opener, thread * 1000 + at, header, payload);
                    assert_eq!(opened.as_deref(), Some(&plain[..]));
                }
                shake(identity);
            });
        }
    });
}
