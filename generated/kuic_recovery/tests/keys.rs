//! What a connection's keys refuse, and with `klaw`, that two endpoints that follow RFC 9001 keep reading each other
//! while both start key phases, over a network that loses, repeats and reorders their packets.
//!
//! An endpoint is a function of its steps, which `rattle/kuic_recovery/src/replay.rt` replays. So this runs the translated code
//! itself, and no copy of its rules.

use kuic_recovery::replay;

/// The secret of the first key phase. Each other has the one after.
const SECRET: u8 = 100;

const INITIAL: u8 = 0;
const HANDSHAKE: u8 = 1;
const DATA: u8 = 2;

/// What came of a packet that wasn't opened.
const FORGED: u64 = 60;
const EXHAUSTED: u64 = 64;

/// More than any test here uses.
const MANY: u64 = 1 << 60;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Keys(Vec<u8>);

/// How the keys are after some steps, and what came of the last one.
struct Now {
    phase: u8,
    timer: Option<u64>,
    log: Vec<u64>,
}

#[derive(Debug, PartialEq, Eq)]
enum Room {
    Free,
    Last,
    Used,
}

impl Keys {
    /// `first` is how many packets the first key phase has, `seals` how many a key may seal, and `failures` how many may not open.
    fn new(first: u64, seals: u64, failures: u64) -> Keys {
        Keys([first, seals, failures].map(u64::to_be_bytes).concat())
    }

    /// After the handshake.
    fn confirmed(first: u64, seals: u64, failures: u64) -> Keys {
        let mut keys = Keys::new(first, seals, failures);
        keys.install(DATA);
        keys.confirm();
        keys
    }

    fn step(&mut self, step: u8, which: u8, more: &[u8]) -> Now {
        self.0.extend([step, which]);
        self.0.extend(more);
        self.now()
    }

    fn now(&self) -> Now {
        let all = replay(&self.0);
        let (bit, secret, timer) = (all[0], all[1] as u8, all[3]);
        let phase = secret.wrapping_sub(SECRET);
        assert!(bit == u64::from(phase % 2) || phase > 200, "{all:?}");
        Now {
            phase,
            timer: (timer == 1).then(|| all[4]),
            log: all[4 + timer as usize..].to_vec(),
        }
    }

    fn install(&mut self, space: u8) {
        self.step(0, space, &[SECRET]);
    }

    fn confirm(&mut self) {
        self.step(1, 0, &[]);
    }

    fn update(&mut self) -> bool {
        self.step(2, 0, &[]).log == [1]
    }

    fn seal(&mut self, space: u8, path: u8, payload: &[u8]) -> (Room, Vec<u8>) {
        let mut more = vec![path, payload.len() as u8];
        more.extend(payload);
        let log = self.step(3, space, &more).log;
        let room = match log[0] {
            0 => Room::Free,
            1 => Room::Last,
            _ => Room::Used,
        };
        let packet = log.get(2..).unwrap_or(&[]);
        (room, packet.iter().map(|&it| it as u8).collect())
    }

    /// The peer acknowledged the packet of a path that many before its last.
    fn acked(&mut self, path: u8, distance: u8) {
        self.step(4, path, &[distance]);
    }

    fn advance(&mut self, now: u64) {
        self.step(5, 0, &now.to_be_bytes());
    }

    /// Gives the number and the payload, or why there are none.
    fn receive(&mut self, path: u8, packet: &[u8], now: u64) -> Result<(u64, Vec<u8>), u64> {
        let mut more = now.to_be_bytes().to_vec();
        more.push(packet.len() as u8);
        more.extend(packet);
        let log = self.step(6, path, &more).log;
        match log[..] {
            // It is no stateless reset.
            [0, number, _, ref payload @ ..] => {
                Ok((number, payload.iter().map(|&it| it as u8).collect()))
            }
            [0, code] | [code] => Err(code),
            _ => panic!("{log:?}"),
        }
    }
}

/// A packet of 1-RTT that the peer sealed in its first phase, after so many others.
fn from_peer(before: usize) -> Vec<u8> {
    let mut peer = Keys::confirmed(MANY, MANY, MANY);
    for _ in 0..before {
        peer.seal(DATA, 0, b"earlier");
    }
    peer.seal(DATA, 0, b"now").1
}

#[test]
fn no_update_before_the_handshake_is_confirmed() {
    let mut keys = Keys::new(MANY, MANY, MANY);
    keys.install(DATA);
    keys.seal(DATA, 0, b"hello");
    keys.acked(0, 0);
    assert!(!keys.update());
    assert_eq!(keys.now().phase, 0);
    keys.confirm();
    assert!(keys.update());
    assert_eq!(keys.now().phase, 1);
}

#[test]
fn no_update_before_an_ack_of_this_phase() {
    let mut keys = Keys::confirmed(MANY, MANY, MANY);
    assert!(!keys.update());
    keys.seal(DATA, 0, b"hello");
    assert!(!keys.update());
    keys.acked(0, 0);
    assert!(keys.update());
}

#[test]
fn no_update_while_older_packets_may_arrive() {
    let mut keys = Keys::confirmed(MANY, MANY, MANY);
    keys.seal(DATA, 0, b"hello");
    keys.acked(0, 0);
    assert!(keys.update());
    keys.seal(DATA, 0, b"hello");
    // An ACK of the phase before says nothing about this one.
    keys.acked(0, 1);
    assert!(!keys.update());
    keys.acked(0, 0);
    assert!(!keys.update());

    // The peer follows, and three probe timeouts pass.
    let mut peer = Keys::confirmed(MANY, MANY, MANY);
    peer.seal(DATA, 0, b"hello");
    peer.acked(0, 0);
    assert!(peer.update());
    let packet = peer.seal(DATA, 0, b"hello").1;
    assert!(keys.receive(0, &packet, 1000).is_ok());
    assert!(!keys.update());
    let due = keys.now().timer.expect("a timer");
    keys.advance(due - 1);
    assert!(!keys.update());
    keys.advance(due);
    assert!(keys.update());
    assert_eq!(keys.now().phase, 2);
}

#[test]
fn a_key_stops_at_its_limit() {
    for space in [INITIAL, HANDSHAKE, DATA] {
        let mut keys = Keys::new(MANY, 5, MANY);
        keys.install(space);
        let rooms: Vec<Room> = (0..7).map(|_| keys.seal(space, 0, b"hello").0).collect();
        // Of the last packets, one has to say that the connection closes. A 1-RTT packet may cost two numbers.
        let is_free = if space == DATA { 3 } else { 4 };
        for (at, room) in rooms.iter().enumerate() {
            let is = match at {
                5.. => Room::Used,
                _ if at < is_free => Room::Free,
                _ => Room::Last,
            };
            assert_eq!(*room, is, "packet {at} at level {space}");
        }
    }
}

#[test]
fn a_new_phase_starts_before_the_limit() {
    // It starts 10,000 packets before the limit, or as soon as it may.
    let mut keys = Keys::confirmed(2, 9, MANY);
    for _ in 0..2 {
        assert_eq!(keys.seal(DATA, 0, b"hello").0, Room::Free);
    }
    keys.acked(0, 0);
    assert_eq!(keys.now().phase, 0);
    assert_eq!(keys.seal(DATA, 0, b"hello").0, Room::Free);
    assert_eq!(keys.now().phase, 1);
}

#[test]
fn forged_packets_end_it() {
    let mut keys = Keys::confirmed(MANY, MANY, 2);
    let (good, mut bad) = (from_peer(0), from_peer(1));
    assert_eq!(keys.receive(0, &good, 0), Ok((0, padded(b"now"))));
    *bad.last_mut().expect("bytes") ^= 1;
    assert_eq!(keys.receive(0, &bad, 0), Err(FORGED));
    assert_eq!(keys.receive(0, &bad, 0), Err(FORGED));
    assert_eq!(keys.receive(0, &bad, 0), Err(EXHAUSTED));
    // Nothing opens any more.
    assert_eq!(keys.receive(0, &from_peer(2), 0), Err(EXHAUSTED));
}

/// `Sealing::seal` adds what a header's key samples and the tag.
fn padded(payload: &[u8]) -> Vec<u8> {
    let mut all = payload.to_vec();
    all.extend([0; 6]);
    all
}

/// Only in release builds, as it takes much longer in debug.
#[cfg(all(not(debug_assertions), not(miri), target_pointer_width = "64"))]
mod model {
    use super::{DATA, FORGED, Keys, MANY};
    use klaw::{Disabled, Machine};
    use std::collections::BTreeMap;

    /// What came of a packet that wasn't opened, as it starts a key phase that the peer may not start.
    const UPDATE_ERROR: u64 = 63;

    /// What breaks, as if the endpoints had this bug.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    enum Bug {
        None,
        /// They start a key phase though nobody acknowledged a packet of the one before.
        EarlyUpdate,
        /// They forget the keys before while packets of those are under way.
        EarlyForget,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    struct Scene {
        bug: Bug,
        /// How many packets each side sends, and how many key phases it starts.
        packets: [u8; 2],
        updates: [u8; 2],
        paths: u8,
        /// How often each packet arrives at most.
        copies: u8,
        /// A packet may take longer than three probe timeouts. Otherwise it is lost by then.
        is_slow: bool,
    }

    const SCENE: Scene = Scene {
        bug: Bug::None,
        packets: [3, 3],
        updates: [1, 1],
        paths: 1,
        copies: 1,
        is_slow: false,
    };

    /// Who sent a packet, on which path, and its number there.
    type Name = (usize, u8, u8);

    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    struct Packet {
        bytes: Vec<u8>,
        phase: u8,
        copies: u8,
    }

    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    struct End {
        keys: Keys,
        phase: u8,
        timer: Option<u64>,
        now: u64,
        sent: [u8; 2],
        /// The highest number that it opened on each path.
        opened: [Option<u8>; 2],
        /// The highest key phase of the peer that it saw.
        seen: u8,
        updates: u8,
        has_read_older: bool,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    enum Act {
        Send(usize, u8),
        /// A packet that is lost never comes, so there is no step for it.
        Deliver(Name),
        Update(usize),
        /// Three probe timeouts pass since this side saw that the peer uses its key phase.
        Tick(usize),
    }

    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    struct World {
        scene: Scene,
        ends: [End; 2],
        wire: BTreeMap<Name, Packet>,
        broken: Option<&'static str>,
    }

    const NOT_READ: &str = "a packet that came in time wasn't read";
    const NOT_HONEST: &str = "an endpoint took its peer's key update for an error";
    const APART: &str = "the endpoints are in other key phases than they think";

    impl World {
        fn new(scene: Scene) -> World {
            let end = || {
                let mut keys = Keys::confirmed(MANY, MANY, MANY);
                for _ in 1..scene.paths {
                    keys.step(7, 0, &[]);
                }
                End {
                    keys,
                    phase: 0,
                    timer: None,
                    now: 0,
                    sent: [0; 2],
                    opened: [None; 2],
                    seen: 0,
                    updates: 0,
                    has_read_older: false,
                }
            };
            World {
                scene,
                ends: [end(), end()],
                wire: BTreeMap::new(),
                broken: None,
            }
        }

        fn deliver(&mut self, name: Name) {
            let packet = self.wire.get_mut(&name).expect("the packet is in flight");
            let Packet { bytes, phase, .. } = packet.clone();
            packet.copies -= 1;
            if packet.copies == 0 {
                self.wire.remove(&name);
            }
            let (from, path, number) = name;
            let end = &mut self.ends[1 - from];
            match end.keys.receive(path, &bytes, end.now) {
                Ok((opened, payload)) => {
                    assert_eq!(opened, u64::from(number));
                    let highest = &mut end.opened[usize::from(path)];
                    *highest = (*highest).max(Some(number));
                    end.seen = end.seen.max(phase);
                    end.has_read_older |= phase < end.phase;
                    // One more than the highest number that the peer opened on each path.
                    for path in 0..self.scene.paths {
                        let acked = payload[usize::from(path)];
                        if acked != 0 {
                            let sent = end.sent[usize::from(path)];
                            end.keys.acked(path, sent - acked);
                        }
                    }
                }
                Err(UPDATE_ERROR) => self.broken = Some(NOT_HONEST),
                // Three probe timeouts are over, and so is the packet.
                Err(FORGED) if self.scene.is_slow && phase < end.phase => {}
                Err(_) => self.broken = Some(NOT_READ),
            }
            let now = end.keys.now();
            (end.phase, end.timer) = (now.phase, now.timer);
        }
    }

    impl Machine for World {
        type Event = Act;

        fn step(&self, act: Act, cx: &mut klaw::Step<'_, Self>) -> Result<(), Disabled> {
            if self.broken.is_some() {
                return Err(Disabled);
            }
            let scene = self.scene;
            match act {
                Act::Send(side, path) => {
                    if self.ends[side].sent.iter().sum::<u8>() == scene.packets[side] {
                        return Err(Disabled);
                    }
                    let next = cx.mutate();
                    let end = &mut next.ends[side];
                    let payload = end.opened.map(|it| it.map_or(0, |it| it + 1));
                    let (_, bytes) = end.keys.seal(DATA, path, &payload);
                    let sent = &mut end.sent[usize::from(path)];
                    let packet = Packet {
                        bytes,
                        phase: end.phase,
                        copies: scene.copies,
                    };
                    next.wire.insert((side, path, *sent), packet);
                    *sent += 1;
                }
                Act::Deliver(name) => {
                    if !self.wire.contains_key(&name) {
                        return Err(Disabled);
                    }
                    cx.mutate().deliver(name);
                }
                Act::Update(side) => {
                    let end = &self.ends[side];
                    if end.updates == scene.updates[side] {
                        return Err(Disabled);
                    }
                    let mut keys = end.keys.clone();
                    if scene.bug == Bug::EarlyUpdate {
                        keys.acked(0, 0);
                    }
                    if !keys.update() {
                        return Err(Disabled);
                    }
                    let end = &mut cx.mutate().ends[side];
                    end.updates += 1;
                    end.phase = keys.now().phase;
                    end.keys = keys;
                }
                Act::Tick(side) => {
                    let due = self.ends[side].timer.ok_or(Disabled)?;
                    let next = cx.mutate();
                    let end = &mut next.ends[side];
                    // Both sides sent those of older phases before that.
                    if !scene.is_slow && scene.bug != Bug::EarlyForget {
                        next.wire.retain(|_, it| it.phase >= end.phase);
                    }
                    end.now = due;
                    end.keys.advance(due);
                    end.timer = end.keys.now().timer;
                }
            }
            Ok(())
        }

        fn invariant(&self) -> Result<(), &'static str> {
            if let Some(broken) = self.broken {
                return Err(broken);
            }
            let [first, second] = &self.ends;
            // Each knows that the other is in its phase of now.
            let is_known = first.seen == second.phase && second.seen == first.phase;
            if first.phase.abs_diff(second.phase) > 1 || is_known && first.phase != second.phase {
                return Err(APART);
            }
            Ok(())
        }

        fn events(&self, out: &mut Vec<Act>) {
            for side in 0..2 {
                out.extend((0..self.scene.paths).map(|path| Act::Send(side, path)));
                out.extend([Act::Update(side), Act::Tick(side)]);
            }
            out.extend(self.wire.keys().map(|name| Act::Deliver(*name)));
        }

        fn quiet(&self) -> Result<(), &'static str> {
            Ok(())
        }
    }

    fn holds(scene: Scene) {
        let covered = klaw::checker(World::new(scene))
            .fingerprint()
            .cover("a packet of the phase before is read", |it| {
                it.ends.iter().any(|it| it.has_read_older)
            })
            .cover("both start the same phase", |it| {
                it.ends.iter().all(|it| it.updates == 1 && it.phase == 1)
            })
            .cover("a side starts all that it may", |it| {
                it.ends[0].updates == scene.updates[0]
            })
            .check()
            .unwrap_or_else(|error| panic!("{scene:?}: {error}"));
        println!("{scene:?}: {:?}", covered.stats);
    }

    /// The planted bug breaks this rule, and is found.
    fn breaks(scene: Scene, rule: &str) {
        match klaw::checker(World::new(scene)).check() {
            Err(klaw::Error::Violation(it)) => assert_eq!(it.rule, rule, "{it}"),
            other => panic!("{scene:?}: {other:?}"),
        }
    }

    #[test]
    fn both_may_start_key_phases() {
        holds(SCENE);
    }

    #[test]
    fn packets_may_come_twice() {
        holds(Scene {
            copies: 2,
            packets: [2, 2],
            ..SCENE
        });
    }

    #[test]
    fn two_paths_share_the_keys() {
        holds(Scene {
            paths: 2,
            packets: [3, 2],
            ..SCENE
        });
    }

    #[test]
    fn a_slow_packet_is_no_error() {
        holds(Scene {
            is_slow: true,
            ..SCENE
        });
    }

    #[test]
    fn a_side_may_start_two() {
        holds(Scene {
            updates: [2, 1],
            ..SCENE
        });
    }

    #[test]
    fn an_update_without_an_ack_is_found() {
        let scene = Scene {
            bug: Bug::EarlyUpdate,
            ..SCENE
        };
        breaks(scene, NOT_READ);
    }

    #[test]
    fn keys_that_are_forgotten_early_are_found() {
        let scene = Scene {
            bug: Bug::EarlyForget,
            ..SCENE
        };
        breaks(scene, NOT_READ);
    }
}
