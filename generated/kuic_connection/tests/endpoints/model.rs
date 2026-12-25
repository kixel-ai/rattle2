//! With `klaw`, that two connections finish a handshake and get all that they say across, whatever the network does to a few of their
//! datagrams.
//!
//! The network decides for one datagram after the other. A state is what it decided so far, and to get there both connections start again. So
//! this runs the translated code itself. No two ways to a state are the same, so each schedule within the bounds is run.

use std::collections::BTreeMap;

use klaw::{Disabled, Explore, Machine};
use kuic_connection::defaults;

use crate::net::{Datagram, End, LATENCY, MILLI, START, Setup};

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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Scene {
    /// How many datagrams the network decides on. All later ones arrive.
    decides: usize,
    /// How many of them it does something bad to.
    harms: usize,
    /// How many bytes each end says.
    says: [usize; 2],
    /// Nothing that a timeout sends goes out, as if the endpoints forgot to.
    forgets_probes: bool,
}

const SCENE: Scene = Scene {
    decides: 20,
    harms: 3,
    says: [3000, 2000],
    forgets_probes: false,
};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct World {
    scene: Scene,
    fates: Vec<Fate>,
    end: Outcome,
}

/// How a run ends whose later datagrams all arrive.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Outcome {
    /// How many datagrams there were.
    sent: usize,
    broken: Option<&'static str>,
    took: u64,
}

const NO_HANDSHAKE: &str = "the handshake didn't end";
const NOT_ALL: &str = "not all that was said arrived";
const NOT_CLOSED: &str = "a connection isn't over";

/// More than ten probe timeouts, one after the other.
const PATIENCE: u64 = 60_000 * MILLI;

fn run(scene: Scene, fates: &[Fate]) -> Outcome {
    let mut setup = Setup::new();
    setup.config = defaults();
    let mut now = START;
    let mut ends = [false, true].map(|is_server| End::toy(now, is_server, &setup));
    let mut flights: BTreeMap<(u64, usize), (usize, Datagram)> = BTreeMap::new();
    let mut sent = 0;
    let mut has_said = [false; 2];
    let mut is_probe = [false; 2];
    let mut is_closing = false;
    let broken = loop {
        for side in 0..2 {
            if !has_said[side] && ends[side].conn.is_connected() == Ok(true) {
                has_said[side] = true;
                ends[side].say(vec![side as u8; scene.says[side]]);
            }
            let is_lost = scene.forgets_probes && is_probe[side];
            is_probe[side] = false;
            for it in ends[side].send(now) {
                if is_lost {
                    continue;
                }
                let fate = fates.get(sent).copied().unwrap_or(Fate::Arrives);
                let times: &[u64] = match fate {
                    Fate::Arrives => &[1],
                    Fate::Lost => &[],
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
        broken,
        took: now - START,
    }
}

impl World {
    fn new(scene: Scene) -> World {
        World {
            scene,
            fates: Vec::new(),
            end: run(scene, &[]),
        }
    }

    fn harms(&self) -> usize {
        self.fates.iter().filter(|it| **it != Fate::Arrives).count()
    }

    fn is_over(&self) -> bool {
        self.fates.len() == self.scene.decides.min(self.end.sent)
    }
}

impl Machine for World {
    type Event = Fate;
    type Output = ();

    fn step(&mut self, fate: Fate, _: &mut Vec<()>) -> Result<(), Disabled> {
        if self.is_over() || fate != Fate::Arrives && self.harms() == self.scene.harms {
            return Err(Disabled);
        }
        self.fates.push(fate);
        // That one more arrives is what the last run had already.
        if fate != Fate::Arrives {
            self.end = run(self.scene, &self.fates);
        }
        Ok(())
    }

    fn invariant(&self) -> Result<(), &'static str> {
        self.end.broken.map_or(Ok(()), Err)
    }
}

impl Explore for World {
    fn events(&self, out: &mut Vec<Fate>) {
        out.extend([
            Fate::Arrives,
            Fate::Lost,
            Fate::Twice,
            Fate::Late,
            Fate::VeryLate,
        ]);
    }

    fn quiet(&self) -> Result<(), &'static str> {
        Ok(())
    }
}

#[test]
fn all_arrives_whatever_is_lost() {
    let undisturbed = run(SCENE, &[]).took;
    let covered = klaw::checker(World::new(SCENE))
        .cover("the network decides on all that it may", |it, _| {
            it.fates.len() == SCENE.decides
        })
        .cover("it took much longer", move |it, _| {
            it.end.took > undisturbed + 500 * MILLI
        })
        .parallel()
        .check()
        .unwrap_or_else(|error| panic!("{error}"));
    println!("{:?}", covered.stats);
}

/// The rule that breaks if no timeout sends anything.
#[test]
fn probes_that_are_lost_are_found() {
    let scene = Scene {
        forgets_probes: true,
        ..SCENE
    };
    match klaw::checker(World::new(scene)).check() {
        Err(klaw::Error::Violation(it)) => assert_eq!(it.rule, NO_HANDSHAKE, "{it}"),
        other => panic!("{other:?}"),
    }
}

/// `kuic` never sends the third ServerHello again, as its Handshake packets, which the client can't read without that, fill the window.
#[test]
fn a_server_hello_is_sent_until_it_arrives() {
    let mut fates = [Fate::Arrives; 16];
    [3, 7, 15].map(|at| fates[at] = Fate::Lost);
    assert_eq!(run(SCENE, &fates).broken, None);
}
