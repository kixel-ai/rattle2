//! That the table keeps what `rattle/kuic_provider` promises of it: whoever's code panics ends the process, and no answer after an entry's end
//! contradicts one from before. Also what it promises of keys that are gone, and of the comparison of tokens.

use stand_ins::provider::{
    self, HeaderKey, Keeper, Level, PacketKey, Packets, RetryCheck, Session, is_same, seal,
};

/// An entry of each kind. What it does is a toy, or a panic.
#[derive(Clone, Copy)]
struct Toy {
    panics: bool,
}

const SOUND: Toy = Toy { panics: false };
const BROKEN: Toy = Toy { panics: true };

impl Toy {
    fn work(self) {
        assert!(!self.panics, "in Rust");
    }

    fn packets(self) -> Packets {
        Packets {
            seal: Box::new(self),
            open: Box::new(self),
            seals: 5,
            failures: 6,
        }
    }

    fn level(self) -> Level {
        Level {
            hide: Box::new(self),
            show: Box::new(self),
            packets: self.packets(),
        }
    }
}

impl HeaderKey for Toy {
    fn sample_len(&self) -> u8 {
        self.work();
        16
    }

    fn mask(&self, number_at: usize, packet: &mut [u8], _hides: bool) {
        self.work();
        packet[number_at] ^= 1;
    }
}

impl PacketKey for Toy {
    fn tag_len(&self) -> u8 {
        self.work();
        1
    }

    fn seal(&self, _path: u32, _number: u64, packet: &mut [u8], _header_len: usize) {
        self.work();
        *packet.last_mut().expect("a tag") = 9;
    }

    fn open(&self, _: u32, _: u64, packet: &mut [u8], header_len: usize) -> Option<usize> {
        self.work();
        (*packet.last()? == 9).then(|| packet.len() - header_len - 1)
    }
}

impl Session for Toy {
    fn initial_keys(&mut self, _dst_cid: &[u8], _is_server: bool) -> Level {
        self.work();
        SOUND.level()
    }

    fn next_keys(&mut self) -> Packets {
        self.work();
        SOUND.packets()
    }

    fn read(&mut self, _level: u8, _bytes: &[u8]) -> Result<bool, (u64, String)> {
        self.work();
        Ok(true)
    }

    fn write(&mut self, out: &mut Vec<u8>) -> Option<Level> {
        self.work();
        out.push(1);
        None
    }

    fn is_handshaking(&self) -> bool {
        self.work();
        false
    }

    fn params(&self) -> Option<Vec<u8>> {
        self.work();
        Some(vec![2])
    }

    fn retry_check(&self) -> RetryCheck {
        if self.panics {
            |_, _| panic!("in Rust")
        } else {
            |dst_cid, packet| dst_cid == packet
        }
    }

    fn multipath(&self) -> bool {
        self.work();
        true
    }

    fn confirmed(&mut self) {
        self.work();
    }
}

impl Keeper for Toy {
    fn initial_keys(&self, _dst_cid: &[u8]) -> Option<Level> {
        self.work();
        None
    }

    fn retry_tag(&self, _dst_cid: &[u8], _packet: &[u8]) -> [u8; 16] {
        self.work();
        [3; 16]
    }

    fn seal_token(&self, _nonce: &[u8], data: &mut Vec<u8>) {
        self.work();
        data.push(4);
    }

    fn open_token(&self, _nonce: &[u8], data: &mut Vec<u8>) -> bool {
        self.work();
        data.pop() == Some(4)
    }

    fn sign(&self, _data: &[u8]) -> [u8; 32] {
        self.work();
        [5; 32]
    }

    fn is_fresh(&self, _nonce: u128, _issued: u64, _lifetime: u64) -> bool {
        self.work();
        true
    }
}

/// The numbers of an entry of each kind.
struct Numbers {
    session: u64,
    header: u64,
    packet: u64,
    random: u64,
    tokens: u64,
    keeper: u64,
}

impl Numbers {
    fn of(toy: Toy) -> Numbers {
        let random = provider::add_random(move |high| {
            toy.work();
            // More than it may give.
            high.saturating_add(1)
        });
        let tokens = provider::add_tokens(move |ip, _port| {
            toy.work();
            Some(ip.to_vec())
        });
        // Its keys come from a session, which has to work for that.
        struct Giver(Toy);
        impl Session for Giver {
            fn initial_keys(&mut self, _: &[u8], _: bool) -> Level {
                self.0.level()
            }
            fn next_keys(&mut self) -> Packets {
                self.0.packets()
            }
            fn read(&mut self, _: u8, _: &[u8]) -> Result<bool, (u64, String)> {
                Ok(false)
            }
            fn write(&mut self, _: &mut Vec<u8>) -> Option<Level> {
                None
            }
            fn is_handshaking(&self) -> bool {
                true
            }
            fn params(&self) -> Option<Vec<u8>> {
                None
            }
            fn retry_check(&self) -> RetryCheck {
                |_, _| false
            }
        }
        let giver = provider::add_session(Box::new(Giver(toy)));
        let [header, _, packet, ..] = provider::initial_keys(giver, &[], false);
        provider::end(giver);
        Numbers {
            session: provider::add_session(Box::new(toy)),
            header,
            packet,
            random,
            tokens,
            keeper: provider::add_keeper(Box::new(toy)),
        }
    }

    fn end(&self) {
        let Self {
            session,
            header,
            packet,
            random,
            tokens,
            keeper,
        } = *self;
        for id in [session, header, packet, random, tokens, keeper] {
            provider::end(id);
        }
    }
}

type Call = (&'static str, fn(&Numbers));

/// Each call that runs an entry's code, by name.
const CALLS: [Call; 21] = [
    ("initial_keys", |it| {
        _ = provider::initial_keys(it.session, &[], true)
    }),
    ("next_keys", |it| _ = provider::next_keys(it.session)),
    ("read", |it| _ = provider::read(it.session, 0, &[])),
    ("write", |it| _ = provider::write(it.session)),
    ("is_handshaking", |it| {
        _ = provider::is_handshaking(it.session)
    }),
    ("params", |it| _ = provider::params(it.session)),
    ("multipath", |it| _ = provider::multipath(it.session)),
    ("confirmed", |it| provider::confirmed(it.session)),
    ("is_retry", |it| {
        _ = provider::is_retry(it.session, &[], &[])
    }),
    ("sample_len", |it| _ = provider::sample_len(it.header)),
    ("mask", |it| provider::mask(it.header, 0, &mut [0; 4], true)),
    ("tag_len", |it| _ = provider::tag_len(it.packet)),
    ("seal", |it| provider::seal(it.packet, 0, 0, &mut [0; 4], 1)),
    ("open", |it| {
        _ = provider::open(it.packet, 0, 0, &mut [0; 4], 1)
    }),
    ("random", |it| _ = provider::random(it.random, 7)),
    ("token", |it| _ = provider::token(it.tokens, &[1; 4], 1)),
    ("server_keys", |it| {
        _ = provider::server_keys(it.keeper, &[])
    }),
    ("retry_tag", |it| {
        _ = provider::retry_tag(it.keeper, &[], &[])
    }),
    ("seal_token", |it| {
        _ = provider::seal_token(it.keeper, &[0; 16], vec![])
    }),
    ("open_token", |it| {
        _ = provider::open_token(it.keeper, &[0; 16], vec![])
    }),
    ("sign", |it| _ = provider::sign(it.keeper, &[])),
];

/// Those whose contract leaves no answer once the entry ended.
const NEED: [&str; 6] = [
    "is_retry",
    "open",
    "random",
    "seal_token",
    "open_token",
    "sign",
];

#[test]
fn entries_answer() {
    let it = Numbers::of(SOUND);
    for (_, call) in CALLS {
        call(&it);
    }
    assert!(provider::is_retry(it.session, b"a", b"a"));
    assert!(!provider::is_retry(it.session, b"a", b"b"));
    assert!(provider::multipath(it.session));
    assert_eq!(provider::random(it.random, 7), 7);
    assert_eq!(
        provider::open(it.packet, 0, 0, &mut [0, 0, 0, 9], 1),
        Some(2)
    );
    assert_eq!(provider::open(it.packet, 0, 0, &mut [0; 4], 1), None);
    let sealed = provider::seal_token(it.keeper, &[0; 16], vec![1]);
    assert_eq!(
        provider::open_token(it.keeper, &[0; 16], sealed),
        Some(vec![1])
    );
    assert!(provider::is_fresh(it.keeper, 0, 0, 0));
    it.end();
}

/// What asks for nothing that a proof knows gets an answer without an entry, and so does 0, which never names one.
#[test]
fn what_is_missing_gives_nothing() {
    let it = Numbers::of(SOUND);
    it.end();
    for (name, call) in CALLS {
        if !NEED.contains(&name) {
            call(&it);
        }
    }
    assert_eq!(provider::initial_keys(it.session, &[], true), [0; 6]);
    assert!(provider::read(it.session, 0, &[]).is_err());
    assert!(provider::is_handshaking(it.session));
    assert!(!provider::multipath(it.session));
    assert!(!provider::is_fresh(it.keeper, 0, 0, 0));
    let mut packet = [1; 4];
    provider::seal(it.packet, 0, 0, &mut packet, 1);
    assert_eq!(packet, [0; 4]);
    assert_eq!(provider::open(0, 0, 0, &mut [9; 4], 1), None);
    assert!(!provider::is_retry(0, &[], &[]));
    // Twice is as good as once.
    it.end();
}

/// Nothing may leave in the clear, so all of it is wiped, the header too.
#[test]
fn a_missing_key_wipes_the_packet() {
    for len in [0, 1, 15, 16, 17, 1200] {
        let mut packet = vec![5; len];
        // No entry has the number 0.
        seal(0, 0, 0, &mut packet, len.min(10));
        assert_eq!(packet, vec![0; len]);
    }
}

#[test]
fn it_compares_all_bytes() {
    let one: [u8; 16] = std::array::from_fn(|at| (at * 37) as u8);
    assert!(is_same(one, one) && is_same([0; 16], [0; 16]) && is_same([255; 16], [255; 16]));
    for at in 0..16 {
        for bit in 0..8 {
            let mut other = one;
            other[at] ^= 1 << bit;
            assert!(!is_same(one, other) && !is_same(other, one));
            // The same difference twice doesn't cancel out.
            other[(at + 1) % 16] ^= 1 << bit;
            assert!(!is_same(one, other));
        }
    }
}

#[cfg(not(any(miri, target_family = "wasm")))]
mod ends {
    use std::process::{Command, Output};

    use super::*;

    const CHILD: &str = "RATTLE2_ENDS";

    /// Runs this test again as a process of its own, which does what `case` says.
    fn child(test: &str, case: &str) -> Output {
        let own = std::env::current_exe().expect("this test");
        // The kernel can't start a program for another machine.
        let mut command = match std::env::var_os("RATTLE2_EMULATOR") {
            Some(emulator) => {
                let mut command = Command::new(emulator);
                command.arg(own);
                command
            }
            None => Command::new(own),
        };
        command
            .args(["--exact", test, "--nocapture"])
            .env(CHILD, case)
            .output()
            .expect("it runs")
    }

    fn aborts(output: Output, case: &str, says: &str) {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        // Else it may have died before the call.
        assert!(stdout.contains("it calls"), "{case}: {stdout}{stderr}");
        assert!(!stdout.contains("it came back"), "{case}: {stdout}");
        assert!(!output.status.success(), "{case}");
        assert!(stderr.contains(says), "{case}: {stderr}");
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            const SIGABRT: i32 = 6;
            assert_eq!(output.status.signal(), Some(SIGABRT), "{case}");
        }
    }

    /// Notes if the call gives or unwinds.
    fn attempt(call: impl FnOnce()) {
        println!("it calls");
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(call));
        println!("it came back");
    }

    #[test]
    fn a_panic_aborts() {
        if let Ok(case) = std::env::var(CHILD) {
            if case == "end" {
                struct Bomb;
                impl Drop for Bomb {
                    fn drop(&mut self) {
                        panic!("in Rust");
                    }
                }
                let bomb = Bomb;
                let id = provider::add_random(move |high| {
                    let _held = &bomb;
                    high
                });
                return attempt(|| provider::end(id));
            }
            let it = Numbers::of(BROKEN);
            if case == "is_fresh" {
                return attempt(|| _ = provider::is_fresh(it.keeper, 0, 0, 0));
            }
            let (_, call) = CALLS.iter().find(|it| it.0 == case).expect("a call");
            return attempt(|| call(&it));
        }
        for case in CALLS.map(|it| it.0).into_iter().chain(["is_fresh", "end"]) {
            aborts(child("ends::a_panic_aborts", case), case, "in Rust");
        }
    }

    #[test]
    fn what_ended_never_answers_otherwise() {
        if let Ok(case) = std::env::var(CHILD) {
            let it = Numbers::of(SOUND);
            let (_, call) = CALLS.iter().find(|it| it.0 == case).expect("a call");
            call(&it);
            it.end();
            return attempt(|| call(&it));
        }
        for case in NEED {
            aborts(
                child("ends::what_ended_never_answers_otherwise", case),
                case,
                "is gone",
            );
        }
    }
}
