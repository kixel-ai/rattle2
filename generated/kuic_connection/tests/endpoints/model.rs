//! With `klaw`, that two connections finish a handshake and get all that they say across, whatever the network does to a few of their
//! datagrams, and whichever of two paths dies, at whatever time.
//!
//! The network decides for one datagram after the other. A state is what it decided so far, and to get there both connections start again. So
//! this runs the translated code itself. No two ways to a state are the same, so each schedule within the bounds is run.

use std::collections::BTreeMap;

use klaw::{Disabled, Machine};
use kuic_connection::{Address, Open, PathState, defaults};

use crate::net::{Datagram, End, LATENCY, MILLI, SERVER_AT, START, Setup};

/// What becomes of a datagram.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Fate {
    Arrives,
    Lost,
    /// It comes again, after all that was under way.
    Twice,
    /// It takes longer than ten later ones, but less than a probe timeout.
    Late,
    /// It takes longer than that.
    VeryLate,
    /// It's lost, and so is all that comes on its path from then on, in both directions.
    Dies,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Scene {
    /// How many datagrams the network decides on. All later ones arrive.
    decides: usize,
    /// How many of them it does something bad to, beside the death of a path.
    harms: usize,
    /// The client opens another path, each end says what it has once both are live, and then one of them dies.
    dies: bool,
    /// How many bytes each end says.
    says: [usize; 2],
    /// Nothing that a timeout sends goes out, as if the endpoints forgot to. If a path may die, that is so once one did.
    forgets_probes: bool,
}

const SCENE: Scene = Scene {
    decides: 20,
    harms: 3,
    dies: false,
    says: [3000, 2000],
    forgets_probes: false,
};

const DEATH: Scene = Scene {
    decides: 32,
    harms: 2,
    dies: true,
    ..SCENE
};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct World<'a> {
    scene: &'a Scene,
    fates: Vec<Fate>,
    end: Outcome,
}

/// How a run ends whose later datagrams all arrive.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Outcome {
    /// How many datagrams there were.
    sent: usize,
    /// How many there were once both ends had two live paths.
    both_live: Option<usize>,
    /// Whether the path that died had been the one that something was said on.
    had_data: Option<bool>,
    broken: Option<&'static str>,
    took: u64,
}

const NO_HANDSHAKE: &str = "the handshake didn't end";
const NOT_ALL: &str = "not all that was said arrived";
const NOT_CLOSED: &str = "a connection isn't over";

/// More than ten probe timeouts, one after the other.
const PATIENCE: u64 = 60_000 * MILLI;

fn run(scene: &Scene, fates: &[Fate]) -> Outcome {
    let mut setup = Setup::new();
    setup.config = defaults();
    setup.config.max_paths = scene.dies.then_some(2);
    let mut now = START;
    let mut ends = [false, true].map(|is_server| End::toy(now, is_server, &setup));
    let mut flights: BTreeMap<(u64, usize), (usize, Datagram)> = BTreeMap::new();
    let mut sent = 0;
    let mut has_said = [false; 2];
    let mut is_probe = [false; 2];
    let mut is_closing = false;
    let mut has_opened = false;
    let mut both_live = None;
    // Where the client is on the path that died.
    let mut dead: Option<Address> = None;
    let mut had_data = None;
    // Where it was on the path that last had what the ends say.
    let mut carrier = None;
    let broken = loop {
        if scene.dies && !has_opened && ends[0].conn.is_connected() == Ok(true) {
            has_opened = true;
            let open = Open {
                socket: Some(1),
                remote: SERVER_AT,
                is_backup: false,
            };
            assert!(ends[0].conn.open_path(now, open).is_ok());
            ends[0].follow(now);
        }
        for side in 0..2 {
            let conn = &mut ends[side].conn;
            let is_ready = if scene.dies {
                conn.path_state(1) == Some(PathState::Live)
            } else {
                conn.is_connected() == Ok(true)
            };
            if !has_said[side] && is_ready {
                has_said[side] = true;
                ends[side].say(vec![side as u8; scene.says[side]]);
            }
            let is_lost = scene.forgets_probes && is_probe[side] && (!scene.dies || dead.is_some());
            is_probe[side] = false;
            if has_said == [true; 2] {
                both_live = both_live.or(Some(sent));
            }
            for it in ends[side].send(now) {
                if is_lost {
                    continue;
                }
                let at = if side == 0 { it.from } else { it.to };
                let fate = fates.get(sent).copied().unwrap_or(Fate::Arrives);
                // A long datagram has some of what was said.
                if has_said[side] && it.bytes.len() >= 1000 {
                    carrier = Some(at);
                }
                if fate == Fate::Dies {
                    dead = Some(at);
                    had_data = Some(carrier == Some(at));
                }
                let times: &[u64] = match fate {
                    _ if dead == Some(at) => &[],
                    Fate::Arrives => &[1],
                    Fate::Lost | Fate::Dies => &[],
                    Fate::Twice => &[1, 3],
                    Fate::Late => &[4],
                    Fate::VeryLate => &[60],
                };
                for (copy, times) in times.iter().enumerate() {
                    flights.insert(
                        (now + times * LATENCY, 2 * sent + copy),
                        (1 - side, it.clone()),
                    );
                }
                sent += 1;
            }
        }
        let is_done = |side: usize| {
            let it = &ends[side].reads;
            it.len() == 1 && it[0].2 && it[0].1.len() == scene.says[1 - side]
        };
        if !is_closing && is_done(0) && is_done(1) {
            is_closing = true;
            ends[0]
                .conn
                .close(now, kuic_connection::VarInt::from_u32(0), Vec::new());
            ends[0].follow(now);
            continue;
        }
        if ends.iter().all(|it| it.is_drained) {
            break None;
        }
        let timeouts = ends.iter().filter_map(|it| it.conn.next_timeout());
        let due = flights.keys().map(|it| it.0).chain(timeouts).min();
        let Some(due) = due.filter(|it| *it < START + PATIENCE) else {
            break Some(NOT_CLOSED);
        };
        if !is_closing && ends.iter_mut().any(|it| it.lost().is_some()) {
            let is_confirmed = ends.iter().all(|it| it.conn.is_confirmed());
            break Some(if is_confirmed { NOT_ALL } else { NO_HANDSHAKE });
        }
        now = due.max(now);
        while let Some(first) = flights.first_entry().filter(|it| it.key().0 <= now) {
            let (to, datagram) = first.remove();
            ends[to].receive(now, &datagram);
        }
        for side in 0..2 {
            if ends[side].is_due(now) {
                ends[side].handle_timeout(now);
                is_probe[side] = true;
            }
        }
    };
    Outcome {
        sent,
        both_live,
        had_data,
        broken,
        took: now - START,
    }
}

impl<'a> World<'a> {
    fn new(scene: &'a Scene) -> Self {
        World {
            scene,
            fates: Vec::new(),
            end: run(scene, &[]),
        }
    }

    fn harms(&self) -> usize {
        let is_harm = |it: &&Fate| !matches!(it, Fate::Arrives | Fate::Dies);
        self.fates.iter().filter(is_harm).count()
    }

    /// Whether the path of the next datagram may die, so that the other one is left.
    fn may_die(&self) -> bool {
        let is_live = self.end.both_live.is_some_and(|it| it <= self.fates.len());
        self.scene.dies && is_live && !self.fates.contains(&Fate::Dies)
    }

    fn is_over(&self) -> bool {
        self.fates.len() == self.scene.decides.min(self.end.sent)
    }
}

impl Machine for World<'_> {
    type Event = Fate;

    fn step(&self, fate: Fate, cx: &mut klaw::Step<'_, Self>) -> Result<(), Disabled> {
        let may = match fate {
            Fate::Arrives => true,
            Fate::Dies => self.may_die(),
            _ => self.harms() < self.scene.harms,
        };
        if self.is_over() || !may {
            return Err(Disabled);
        }
        let next = cx.mutate();
        next.fates.push(fate);
        // That one more arrives is what the last run had already.
        if fate != Fate::Arrives {
            next.end = run(self.scene, &next.fates);
        }
        Ok(())
    }

    fn invariant(&self) -> Result<(), &'static str> {
        self.end.broken.map_or(Ok(()), Err)
    }

    fn events(&self, out: &mut Vec<Fate>) {
        out.extend([
            Fate::Arrives,
            Fate::Lost,
            Fate::Twice,
            Fate::Late,
            Fate::VeryLate,
            Fate::Dies,
        ]);
    }

    fn quiet(&self) -> Result<(), &'static str> {
        Ok(())
    }
}

#[test]
fn all_arrives_whatever_is_lost() {
    let undisturbed = run(&SCENE, &[]).took;
    let covered = klaw::checker(World::new(&SCENE))
        .fingerprint()
        .parallel()
        .cover("the network decides on all that it may", |it| {
            it.fates.len() == SCENE.decides
        })
        .cover("it took much longer", move |it| {
            it.end.took > undisturbed + 500 * MILLI
        })
        .check()
        .unwrap_or_else(|error| panic!("{error}"));
    println!("{:?}", covered.stats);
}

/// Either path may die, with all that is under way later on it, as long as the other one stays.
#[test]
fn all_arrives_whichever_path_dies() {
    let covered = klaw::checker(World::new(&DEATH))
        .fingerprint()
        .parallel()
        .cover("the path with the data dies", |it| {
            it.end.had_data == Some(true)
        })
        .cover("the other one does", |it| it.end.had_data == Some(false))
        .cover("one dies, and the network harms more", |it| {
            it.end.had_data.is_some() && it.harms() == DEATH.harms
        })
        .check()
        .unwrap_or_else(|error| panic!("{error}"));
    println!("{:?}", covered.stats);
}

/// Without probes nobody notices that a path died.
#[test]
fn a_dead_path_is_found_by_probes() {
    let scene = Scene {
        forgets_probes: true,
        harms: 0,
        ..DEATH
    };
    match klaw::checker(World::new(&scene)).check() {
        Err(klaw::Error::Violation(it)) => assert_eq!(it.rule, NOT_ALL, "{it}"),
        other => panic!("{other:?}"),
    }
}

/// The rule that breaks if no timeout sends anything.
#[test]
fn probes_that_are_lost_are_found() {
    let scene = Scene {
        forgets_probes: true,
        ..SCENE
    };
    match klaw::checker(World::new(&scene)).check() {
        Err(klaw::Error::Violation(it)) => assert_eq!(it.rule, NO_HANDSHAKE, "{it}"),
        other => panic!("{other:?}"),
    }
}

/// `kuic` never sends the third ServerHello again, as its Handshake packets, which the client can't read without that, fill the window.
#[test]
fn a_server_hello_is_sent_until_it_arrives() {
    let mut fates = [Fate::Arrives; 16];
    for at in [3, 7, 15] {
        fates[at] = Fate::Lost;
    }
    assert_eq!(run(&SCENE, &fates).broken, None);
}
