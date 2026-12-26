#![cfg(target_pointer_width = "64")]

//! Checks every schedule of two relays that hand sockets over, with `klaw`. The states hold the translated relays themselves. Between
//! them is a stream socket: what one sent arrives in order, also if it exited since, and then the other sees the end.

#![cfg(target_pointer_width = "64")]

use klaw::{Disabled, Error, Fair, Fairness, Machine, Property, Stats, Trace};
use moq_relay::{Act, New, Old};
use std::collections::VecDeque;
use std::hash::{Hash, Hasher};

const SOCKETS: u64 = 3;
/// How many ride on one message.
const MOST: usize = 2;
const TOOK: u8 = b'T';
/// How long a new relay has to serve, and another one to come once the stand-in has left. Only their order matters.
const PATIENCE: u64 = 3;
const WINDOW: u64 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Bug {
    None,
    /// The old relay retires if its successor is gone, so both close the sockets.
    BothClose,
    /// The new relay says that it serves as soon as the old one has sent all.
    TookEarly,
    /// The new relay goes on with the sockets that it has, though more should come.
    ServesSome,
    /// The old relay exits when it is told to, though it can't yet.
    ExitsMidway,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Event {
    /// A new relay starts and connects.
    Connect,
    /// The old relay sends the next sockets.
    Send,
    /// The new relay receives a message.
    Receive,
    /// The new relay starts to accept.
    Serve,
    /// The new relay says so.
    Confirm,
    /// The old relay reads that.
    Hear,
    /// The old relay sees that the new one is gone.
    See,
    /// The old relay's stand-in leaves it.
    Leave,
    /// Time goes on until the old relay has something to do.
    Wait,
    /// The old relay is told to stop.
    Stop,
    /// The old relay is done with its sessions.
    Exit,
    KillOld,
    KillNew,
}

const EVENTS: [Event; 13] = [
    Event::Connect,
    Event::Send,
    Event::Receive,
    Event::Serve,
    Event::Confirm,
    Event::Hear,
    Event::See,
    Event::Leave,
    Event::Wait,
    Event::Stop,
    Event::Exit,
    Event::KillOld,
    Event::KillNew,
];

struct Giver(Old);

impl Giver {
    fn key(&self) -> (bool, Option<usize>, bool, Option<u64>) {
        (
            self.0.accepts(),
            self.0.sent(),
            self.0.listens(),
            self.0.wake(),
        )
    }
}

impl std::fmt::Debug for Giver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.key())
    }
}

impl Clone for Giver {
    fn clone(&self) -> Giver {
        Giver(self.0.copy())
    }
}

impl PartialEq for Giver {
    fn eq(&self, other: &Giver) -> bool {
        self.key() == other.key()
    }
}

impl Eq for Giver {}

impl Hash for Giver {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key().hash(state);
    }
}

struct Taker {
    relay: New,
    arrived: Vec<u64>,
    serves: bool,
    confirmed: bool,
}

impl Taker {
    fn key(&self) -> (&[u64], u64, bool, bool) {
        (
            &self.arrived,
            self.relay.held(),
            self.serves,
            self.confirmed,
        )
    }
}

impl std::fmt::Debug for Taker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.key())
    }
}

impl Clone for Taker {
    fn clone(&self) -> Taker {
        Taker {
            relay: self.relay.copy(),
            arrived: self.arrived.clone(),
            ..*self
        }
    }
}

impl PartialEq for Taker {
    fn eq(&self, other: &Taker) -> bool {
        self.key() == other.key()
    }
}

impl Eq for Taker {}

impl Hash for Taker {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key().hash(state);
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct World {
    bug: Bug,
    old: Option<Giver>,
    new: Option<Taker>,
    /// Copies on their way to the new relay.
    sent: VecDeque<Vec<u64>>,
    answer: Vec<u8>,
    /// How many relays may still start, and how many may be killed.
    starts: u8,
    kills: u8,
    now: u64,
    /// Whether the stand-in may leave, the old relay may be stopped, and a relay may be slow.
    has_time: bool,
    /// When the old relay drains, which its key leaves out while a new one takes over.
    leaves: Option<u64>,
    /// The old relay drains though no other one serves.
    drains: bool,
    /// The old relay was killed before the new one served, or the new one after it confirmed or alone, which no step can prevent. Or the
    /// old one stopped with nobody to take over, which it should.
    is_cut: bool,
    /// The old relay retired, and the new one served on all sockets then.
    is_handed: bool,
    is_early: bool,
}

impl World {
    fn new(starts: u8, kills: u8, has_time: bool, bug: Bug) -> World {
        World {
            bug,
            old: Some(Giver(Old::new(SOCKETS, false))),
            new: None,
            sent: VecDeque::new(),
            answer: Vec::new(),
            starts,
            kills,
            now: 0,
            has_time,
            leaves: None,
            drains: false,
            is_cut: false,
            is_handed: false,
            is_early: false,
        }
    }

    fn new_serves(&self) -> bool {
        self.new.as_ref().is_some_and(|it| it.serves)
    }

    fn old_accepts(&self) -> bool {
        self.old.as_ref().is_some_and(|it| it.0.accepts())
    }

    /// Someone has a copy, or it is on its way to a relay that lives.
    fn is_open(&self, socket: u64) -> bool {
        self.old.is_some()
            || self.sent.iter().flatten().any(|it| *it == socket)
            || self
                .new
                .as_ref()
                .is_some_and(|it| it.arrived.contains(&socket))
    }

    fn end_new(&mut self) {
        self.new = None;
        self.sent.clear();
    }

    /// Follows what the old relay said, and gives whether it has done something.
    fn follow(&mut self, act: Act) {
        match act {
            Act::Retire => {
                self.is_handed = true;
                self.is_early |= !self.new_serves() && !self.is_cut;
            }
            // Its connection is closed, so the new relay stops, unless it serves already.
            Act::TakeBack => {
                self.answer.clear();
                if !self.new.as_ref().is_some_and(|it| it.confirmed) {
                    self.end_new();
                }
            }
            Act::Drain => self.drains = true,
            _ => {}
        }
    }

    fn go(&mut self, event: Event) -> Option<()> {
        match event {
            Event::Connect => {
                if self.starts == 0 || self.new.is_some() || !self.answer.is_empty() {
                    return None;
                }
                let old = &mut self.old.as_mut()?.0;
                if !old.listens() || !old.accepts() {
                    return None;
                }
                self.starts -= 1;
                assert!(matches!(old.connected(self.now, PATIENCE), Act::Offer));
                self.new = Some(Taker {
                    relay: New::new(SOCKETS as usize),
                    arrived: Vec::new(),
                    serves: false,
                    confirmed: false,
                });
            }
            Event::Send => {
                let (from, to) = self.old.as_mut()?.0.batch(MOST)?;
                if self.new.is_some() {
                    self.sent.push_back((from as u64..to as u64).collect());
                }
            }
            Event::Receive => {
                let new = self.new.as_mut()?;
                match self.sent.pop_front() {
                    Some(sockets) => {
                        for socket in sockets {
                            new.relay.arrive(socket);
                            new.arrived.push(socket);
                        }
                    }
                    // The end, before all came. The new relay can't start.
                    None if self.old.is_none() && new.arrived.len() < SOCKETS as usize => {
                        self.end_new();
                    }
                    None => return None,
                }
            }
            Event::Serve => {
                let new = self.new.as_mut()?;
                let has_all = new.arrived.len() == SOCKETS as usize;
                if new.serves || !(has_all || self.bug == Bug::ServesSome) || new.arrived.is_empty()
                {
                    return None;
                }
                if !new.relay.finish() {
                    // It has fewer than it was told of, so it can't serve.
                    self.end_new();
                    return Some(());
                }
                new.serves = new.relay.held() == SOCKETS;
            }
            Event::Confirm => {
                let new = self.new.as_mut()?;
                if new.confirmed || !(new.serves || self.bug == Bug::TookEarly) {
                    return None;
                }
                new.confirmed = true;
                if self.old.is_some() {
                    self.answer.push(TOOK);
                }
            }
            Event::Hear => {
                let old = &mut self.old.as_mut()?.0;
                // It reads once it has sent all.
                let sent = old.sent()?;
                if self.answer.is_empty() || sent < SOCKETS as usize {
                    return None;
                }
                let answer = std::mem::take(&mut self.answer);
                let act = old.answered(&answer);
                self.follow(act);
            }
            Event::See => {
                if self.new.is_some() || !self.answer.is_empty() {
                    return None;
                }
                let old = &mut self.old.as_mut()?.0;
                if old.listens() {
                    return None;
                }
                let act = old.gone();
                assert!(matches!(act, Act::TakeBack));
                if self.bug == Bug::BothClose {
                    self.old = None;
                }
            }
            Event::Leave => {
                let old = &mut self.old.as_mut()?.0;
                if !self.has_time || self.leaves.is_some() || !old.accepts() {
                    return None;
                }
                old.left(self.now, WINDOW);
                self.leaves = Some(self.now + WINDOW);
            }
            Event::Wait => {
                let at = self.old.as_ref()?.0.wake()?;
                if !self.has_time {
                    return None;
                }
                self.now = self.now.max(at);
                while let act @ (Act::TakeBack | Act::Drain) = self.old.as_mut()?.0.due(self.now) {
                    self.follow(act);
                }
                let wake = self.old.as_ref()?.0.wake();
                assert!(wake.is_none_or(|it| it > self.now), "it would spin");
            }
            Event::Stop => {
                if !self.has_time || self.drains || !self.old_accepts() {
                    return None;
                }
                self.drains = true;
            }
            Event::Exit => {
                if self.old_accepts() && !self.drains {
                    return None;
                }
                match self.old.as_ref()?.0.copy().exit() {
                    Some(closed) => assert_eq!(closed, SOCKETS),
                    None if self.bug == Bug::ExitsMidway => {}
                    None => return None,
                }
                self.old = None;
                self.is_cut |= self.new.is_none();
            }
            Event::KillOld => {
                if self.kills == 0 {
                    return None;
                }
                self.old.take()?;
                self.kills -= 1;
                self.is_cut |= !self.new_serves();
            }
            Event::KillNew => {
                if self.kills == 0 {
                    return None;
                }
                self.new.as_ref()?;
                self.kills -= 1;
                // The old relay goes by what the new one said, even if it reads that after the new one is dead.
                self.is_cut |= !self.answer.is_empty() || !self.old_accepts();
                self.end_new();
            }
        }
        Some(())
    }
}

impl Machine for World {
    type Event = Event;

    fn step(&self, event: Event, cx: &mut klaw::Step<'_, Self>) -> Result<(), Disabled> {
        let mut next = self.clone();
        next.go(event).ok_or(Disabled)?;
        cx.replace(next);
        Ok(())
    }

    fn invariant(&self) -> Result<(), &'static str> {
        if self.is_early {
            return Err("the old relay goes only once the new one serves");
        }
        if self.is_cut {
            return Ok(());
        }
        if !(0..SOCKETS).all(|it| self.is_open(it)) {
            return Err("every socket has an owner");
        }
        if !self.old_accepts() && !self.new_serves() {
            return Err("a relay accepts on the sockets");
        }
        Ok(())
    }

    fn events(&self, out: &mut Vec<Event>) {
        out.extend(EVENTS);
    }

    fn quiet(&self) -> Result<(), &'static str> {
        match self.is_cut || self.new_serves() || (self.old_accepts() && self.starts == 0) {
            true => Ok(()),
            false => Err("the relays come to an end"),
        }
    }
}

impl Fair for World {
    type Class = Event;

    /// Whatever a relay can do, it does at some time. Nobody has to be killed, stopped or slow.
    fn fairness(&self, event: &Event, _: &Self, out: &mut Vec<Fairness<Event>>) {
        if !matches!(
            event,
            Event::KillOld | Event::KillNew | Event::Leave | Event::Wait | Event::Stop
        ) {
            out.push(Fairness::Weak(*event));
        }
    }
}

fn check(world: World) -> Result<Stats, Error<Trace<World>>> {
    klaw::checker(world)
        .fingerprint()
        .check()
        .map(|report| report.stats)
}

#[test]
#[cfg_attr(miri, ignore = "too many schedules")]
fn every_socket_has_an_owner() {
    for (starts, kills) in [(1, 0), (1, 1), (1, 2), (2, 1), (3, 2)] {
        let world = World::new(starts, kills, true, Bug::None);
        let stats = check(world.clone()).unwrap_or_else(|error| panic!("{error}"));
        println!("{starts} new relays, {kills} killed: {stats:?}");
        // The handoff does happen, and also after a new relay was killed.
        let handed = klaw::checker(world).find(|it| it.is_handed && it.kills == 0);
        assert!(handed.expect("no bound").is_some(), "{starts} {kills}");
    }
}

/// If nobody is killed, the new relay serves and the old one leaves.
#[test]
#[cfg_attr(miri, ignore = "too many schedules")]
fn the_handoff_ends() {
    klaw::checker(World::new(1, 0, false, Bug::None))
        .live(&[Property::eventually(
            "the new relay serves alone",
            |it: &World| it.old.is_none() && it.new_serves(),
        )])
        .unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn the_model_is_sound() {
    klaw::checker(World::new(1, 1, true, Bug::None))
        .audit()
        .check()
        .unwrap_or_else(|error| panic!("{error}"));
}

#[track_caller]
fn assert_rule(bug: Bug, rule: &str) {
    match check(World::new(1, 1, true, bug)) {
        Ok(stats) => panic!("the bug passes: {stats:?}"),
        Err(error) => assert_eq!(error.rule(), Some(rule), "{error}"),
    }
}

#[test]
#[cfg_attr(miri, ignore = "too many schedules")]
fn a_socket_that_both_close_is_found() {
    assert_rule(Bug::BothClose, "every socket has an owner");
    assert_rule(Bug::ExitsMidway, "every socket has an owner");
    assert_rule(
        Bug::TookEarly,
        "the old relay goes only once the new one serves",
    );
}

/// `Arriving::finish` refuses to go on with fewer sockets than the old relay said, so this isn't a bug that the model sees.
#[test]
#[cfg_attr(miri, ignore = "too many schedules")]
fn a_relay_without_all_sockets_cannot_serve() {
    check(World::new(1, 1, true, Bug::ServesSome)).unwrap_or_else(|error| panic!("{error}"));
}
