//! Both engines on a small protocol, and that each sees what is planted in it. A sender gives the receiver a few items, one after
//! the other, and sends each again until it hears that it came.

use sim::{Budget, Env, Faults, Input, Life, Node, Order, Packet, Refused, Sent, World};
use sim::{Event, Schedule, Seeded, replay};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Bug {
    None,
    /// Never sends an item again.
    Forgets,
    /// Takes an item each time that it comes.
    TakesTwice,
    /// Sends as much as before however often nothing comes back.
    StaysLarge,
    /// Panics on what comes twice.
    Panics,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Parcel {
    Item { number: u8, size: usize },
    Got(u8),
}

impl Packet for Parcel {
    fn size(&self) -> usize {
        match self {
            Parcel::Item { size, .. } => *size,
            Parcel::Got(_) => 20,
        }
    }
}

const LARGE: usize = 1400;
const SMALL: usize = 1200;
const WAIT: u64 = 10;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct End {
    bug: Bug,
    /// Whom it sends to, how many items, and up to which that one has them.
    sends: Option<(usize, u8, u8)>,
    size: usize,
    is_started: bool,
    /// When it sends again.
    deadline: Option<u64>,
    /// Whether it says each `WAIT` that it is there, forever.
    keeps_alive: bool,
    /// Which item it takes next, and how many it took.
    next: u8,
    taken: u8,
    out: Vec<Sent<Parcel>>,
}

impl End {
    fn new(bug: Bug, sends: Option<(usize, u8)>) -> End {
        End {
            bug,
            sends: sends.map(|(to, count)| (to, count, 0)),
            size: LARGE,
            is_started: false,
            deadline: None,
            keeps_alive: false,
            next: 0,
            taken: 0,
            out: Vec::new(),
        }
    }

    fn left(&self) -> Option<(usize, u8)> {
        let (to, count, done) = self.sends?;
        (done < count).then_some((to, done))
    }

    fn send(&mut self, now: u64) {
        let Some((to, number)) = self.left() else {
            self.deadline = None;
            return;
        };
        let size = self.size;
        self.out.push(Sent {
            to,
            packet: Parcel::Item { number, size },
        });
        self.deadline = (self.bug != Bug::Forgets).then_some(now + WAIT);
    }
}

impl Node for End {
    /// To send the next item.
    type Action = ();
    type Packet = Parcel;
    /// How many items it has to send and took.
    type Seen = (u8, u8);

    const REBASES: bool = true;

    fn actions(&self, out: &mut Vec<()>) {
        if self.left().is_some() && !self.is_started {
            out.push(());
        }
    }

    fn step(&mut self, input: Input<(), Parcel>, env: &Env) -> Result<(), Refused> {
        match input {
            Input::Act(()) => {
                if self.is_started || self.left().is_none() {
                    return Err(Refused);
                }
                self.is_started = true;
                self.send(env.now);
            }
            Input::Timer => {
                if self.bug != Bug::StaysLarge {
                    self.size = SMALL;
                }
                self.send(env.now);
                if self.keeps_alive {
                    self.deadline = Some(env.now + WAIT);
                }
            }
            Input::Packet { from, packet } => match packet {
                Parcel::Item { number, .. } => {
                    let is_new = number == self.next;
                    assert!(is_new || self.bug != Bug::Panics, "it came twice");
                    if is_new || self.bug == Bug::TakesTwice {
                        self.taken += 1;
                    }
                    self.next += u8::from(is_new);
                    self.out.push(Sent {
                        to: from,
                        packet: Parcel::Got(number),
                    });
                }
                Parcel::Got(number) => {
                    let Some((_, _, done)) = &mut self.sends else {
                        return Err(Refused);
                    };
                    if number != *done {
                        return Err(Refused);
                    }
                    *done += 1;
                    self.send(env.now);
                }
            },
            Input::Connected(_) | Input::Disconnected(_) => self.send(env.now),
            // It sends what it has before it goes.
            Input::Drain => {
                self.is_started = true;
                self.send(env.now);
            }
            Input::Memory => return Err(Refused),
        }
        Ok(())
    }

    fn poll_out(&mut self) -> Option<Sent<Parcel>> {
        (!self.out.is_empty()).then(|| self.out.remove(0))
    }

    fn next_deadline(&self) -> Option<u64> {
        self.deadline
    }

    fn is_timer_owed(&self) -> bool {
        self.left().is_some()
    }

    fn rebase(&mut self, by: u64) {
        self.deadline = self.deadline.map(|it| it.saturating_sub(by));
    }

    /// The receiver has what it took on disk.
    fn successor(&self) -> Option<End> {
        Some(self.clone())
    }

    fn seen(&self) -> (u8, u8) {
        let count = self.sends.map_or(0, |(_, count, _)| count);
        (count, if count > 0 { 0 } else { self.taken })
    }

    fn invariant(&self) -> Result<(), &'static str> {
        Ok(())
    }

    fn together(all: &[(u8, u8)]) -> Result<(), &'static str> {
        let sum = |of: fn(&(u8, u8)) -> u8| all.iter().map(of).map(u32::from).sum::<u32>();
        match sum(|it| it.1) <= sum(|it| it.0) {
            true => Ok(()),
            false => Err(TWICE),
        }
    }

    fn quiet(&self) -> Result<(), &'static str> {
        match self.left() {
            None => Ok(()),
            Some(_) => Err(UNDONE),
        }
    }
}

const TWICE: &str = "no item is taken twice";
const UNDONE: &str = "every item arrives";

fn pair(bug: Bug, items: u8, order: Order, faults: Faults) -> World<End> {
    let nodes = vec![End::new(bug, Some((1, items))), End::new(bug, None)];
    World::new(nodes, order, faults)
}

/// Loses and repeats some, for ever.
const LOSSY: Faults = Faults {
    drops: Budget::Unlimited,
    ..Faults::NONE
};

const SCHEDULE: Schedule = Schedule {
    steps: 400,
    settle: 10_000,
    trouble: 3,
    rare: 20,
    tick: 4,
    shrinks: 1000,
};

/// Eight nodes, each of which sends to the next.
fn ring(items: u8) -> World<End> {
    let nodes = (0..8).map(|it| End::new(Bug::None, Some(((it + 1) % 8, items))));
    let faults = Faults {
        drops: Budget::Unlimited,
        duplicates: Budget::Unlimited,
        cuts: Budget::Unlimited,
        early: Budget::Unlimited,
        kills: Budget::Unlimited,
        black_hole: Some(1300),
        ..Faults::NONE
    };
    let links: Vec<_> = (0..8).map(|it| (it, (it + 1) % 8)).collect();
    World::new(nodes.collect(), Order::Any, faults)
        .with_links(&links)
        .with_skew(5)
}

#[test]
fn many_nodes_come_to_rest_after_any_faults() {
    let schedule = Schedule {
        steps: 20_000,
        rare: 200,
        ..SCHEDULE
    };
    let seeds = if cfg!(debug_assertions) { 4 } else { 40 };
    let seeded = Seeded::new(schedule, |_| ring(100));
    for seed in 0..seeds {
        let world = seeded.run(seed).unwrap_or_else(|it| panic!("{it}"));
        assert!(world.is_settled());
        assert!(world.nodes().iter().all(|it| it.taken == 100));
    }
}

#[test]
fn a_seed_always_does_the_same() {
    let seeded = Seeded::new(SCHEDULE, |_| ring(3));
    assert_eq!(seeded.midway(5, 300), seeded.midway(5, 300));
    assert_ne!(seeded.midway(5, 300), seeded.midway(6, 300));
}

fn planted(bug: Bug, faults: Faults) -> sim::Failure<()> {
    let make = move |_| pair(bug, 2, Order::Any, faults);
    let seeded = Seeded::new(SCHEDULE, make);
    let found = (0..50).find_map(|seed| seeded.run(seed).err());
    let failure = found.expect("one of the seeds finds it");
    // The trace alone does it again, without the seed.
    if bug != Bug::Panics {
        let again = replay(make(0), &failure.trace, SCHEDULE.settle);
        assert_eq!(again.err(), Some(failure.rule));
    }
    failure
}

const ONCE: Faults = Faults {
    drops: Budget::Times(1),
    duplicates: Budget::Times(1),
    ..Faults::NONE
};

/// What is left of each trace is as short as it gets.
#[test]
fn seeds_find_what_is_planted_and_say_it_shortly() {
    let lost = planted(Bug::Forgets, ONCE);
    assert_eq!(lost.rule, UNDONE);
    let drop = Event::Drop {
        from: 0,
        to: 1,
        nth: 0,
    };
    assert_eq!(lost.trace, [Event::Act(0, ()), drop], "{lost}");

    let twice = planted(Bug::TakesTwice, ONCE);
    assert_eq!(twice.rule, TWICE);
    assert!(twice.trace.len() <= 4, "{twice}");
}

#[cfg(panic = "unwind")]
#[test]
fn a_panic_has_a_trace_too() {
    let failure = planted(Bug::Panics, ONCE);
    assert_eq!(failure.rule, "it panicked");
    assert!(failure.trace.len() <= 4, "{failure}");
}

/// Time alone makes no timer early that the faults don't allow.
#[test]
fn time_stops_before_a_timer_while_something_is_on_its_way() {
    let mut world = pair(Bug::None, 1, Order::Any, Faults::NONE);
    assert!(world.step(Event::Act(0, ())).is_ok());
    assert!(world.step(Event::Pass(WAIT)).is_err());
    assert!(world.step(Event::Pass(WAIT - 1)).is_ok());
    assert!(world.step(Event::FireTimer(0)).is_err());
}

/// One that only keeps a connection alive fires first, and hides no other.
#[test]
fn a_timer_that_is_owed_is_waited_for() {
    let make = |_| {
        let mut nodes = [End::new(Bug::None, Some((1, 1))), End::new(Bug::None, None)];
        nodes[0].is_started = true;
        nodes[0].deadline = Some(10 * WAIT);
        nodes[1].keeps_alive = true;
        nodes[1].deadline = Some(WAIT);
        World::new(nodes.into(), Order::Any, Faults::NONE)
    };
    assert!(make(0).goes_on());
    let world = Seeded::new(SCHEDULE, make).run(0);
    assert!(world.unwrap_or_else(|it| panic!("{it}")).is_settled());
}

/// Every schedule of two items, with these faults.
#[cfg(target_pointer_width = "64")]
mod exhaustive {
    use super::*;
    use klaw::{Error, Property, Stats};

    type Checked = Result<Stats, Box<Error<World<End>>>>;

    fn live(world: World<End>) -> Checked {
        Ok(klaw::checker(world).live(&[Property::settles(REST, World::is_settled)])?)
    }

    fn safe(world: World<End>) -> Checked {
        Ok(klaw::checker(world).check()?)
    }

    const REST: &str = "all come to rest";

    /// With `klaw`'s own checks of the model, and comparing whole states.
    fn holds(world: World<End>) -> Stats {
        let sound = klaw::checker(world.clone()).audit().exact().check();
        let stats = sound.unwrap_or_else(|it| panic!("{it}"));
        live(world).unwrap_or_else(|it| panic!("{it}"));
        println!("{stats:?}");
        stats
    }

    fn breaks(checked: Checked, rule: &str) {
        let error = checked.expect_err("something is planted");
        assert_eq!(error.rule(), Some(rule), "{error}");
    }

    #[test]
    fn all_arrive_however_often_some_are_lost() {
        let faults = Faults {
            duplicates: Budget::Times(1),
            early: Budget::Times(2),
            ..LOSSY
        };
        holds(pair(Bug::None, 2, Order::Any, faults));
    }

    #[test]
    fn a_lost_wake_is_seen() {
        let world = |bug| pair(bug, 2, Order::Any, ONCE);
        breaks(safe(world(Bug::Forgets)), UNDONE);
        breaks(safe(world(Bug::TakesTwice)), TWICE);
        holds(world(Bug::None));
    }

    /// Nobody sleeps here, so only a rule about whole runs sees it.
    #[test]
    fn a_black_hole_needs_smaller_packets() {
        let faults = Faults {
            black_hole: Some(1300),
            ..Faults::NONE
        };
        let world = |bug| pair(bug, 2, Order::Any, faults);
        safe(world(Bug::StaysLarge)).expect("no state is wrong");
        breaks(live(world(Bug::StaysLarge)), REST);
        holds(world(Bug::None));
    }

    /// Its timers never stop, and still there are few states.
    #[test]
    fn timers_that_start_again_come_back_to_the_same_states() {
        for skew in [0, 3, WAIT] {
            let mut nodes = vec![End::new(Bug::None, Some((1, 1))), End::new(Bug::None, None)];
            for it in &mut nodes {
                it.keeps_alive = true;
                it.deadline = Some(WAIT);
            }
            holds(World::new(nodes, Order::Any, LOSSY).with_skew(skew));
        }
    }

    #[test]
    fn a_connection_that_breaks_starts_again() {
        let faults = Faults {
            cuts: Budget::Times(2),
            kills: Budget::Times(1),
            drains: Budget::Times(1),
            ..Faults::NONE
        };
        let world = pair(Bug::None, 2, Order::Reliable, faults);
        let covered = klaw::checker(world.clone())
            .cover("one is killed after it took some", |it, _| {
                !it.processes().is_up(1) && it.nodes()[1].taken > 0
            })
            .cover("one drains and may be killed", |it, _| {
                it.processes().life(0) == Life::Draining && it.faults().kills.is_left()
            })
            .cover("a cut link loses a packet", |it, _| {
                !it.fabric().is_up(0, 1) && it.nodes()[0].is_started
            })
            .check();
        covered.unwrap_or_else(|it| panic!("{it}"));
        holds(world);
    }

    /// Without a timer, what an end sends as it hears of the connection has to arrive.
    #[test]
    fn a_new_connection_loses_nothing() {
        let faults = Faults {
            cuts: Budget::Times(1),
            ..Faults::NONE
        };
        holds(pair(Bug::Forgets, 2, Order::Reliable, faults));
        let faults = Faults {
            kills: Budget::Times(1),
            ..Faults::NONE
        };
        holds(pair(Bug::Forgets, 2, Order::Reliable, faults));
    }

    #[test]
    fn packets_that_overtake_others_do_no_harm() {
        let faults = Faults {
            duplicates: Budget::Times(1),
            reorders: Budget::Times(1),
            early: Budget::Times(1),
            ..Faults::NONE
        };
        holds(pair(Bug::None, 2, Order::Mostly, faults));
    }
}
