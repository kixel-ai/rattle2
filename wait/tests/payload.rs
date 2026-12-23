//! Checks the protocol of `Channel` with `klaw`: a value with a lock of its own beside the generated `Notifier`.
//!
//! The lock makes a write one step, since nobody sees the value during it. Its wakes come after.

#![expect(
    clippy::result_large_err,
    reason = "an error has the trace that a failure prints"
)]

use klaw::{Disabled, Error, Explore, Fair, Machine, Property, Stats};
use rattle_wait::{Notifier, Registered, State};

const READERS: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Bug {
    None,
    /// Reads the version after the value.
    VersionLast,
    /// Publishes, and changes the value only after it let go of the lock.
    PublishFirst,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Reader {
    Start,
    /// Has read the version.
    Look(State),
    /// Has read the value, and then has to wait.
    Register(State),
    /// Read the value before the version.
    Late,
    Asleep,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Event {
    Write,
    Change,
    Deliver,
    Read(usize),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct World {
    notifier: Notifier,
    value: u8,
    writes: u8,
    is_changing: bool,
    woken: Vec<u64>,
    readers: [Reader; READERS],
    bug: Bug,
}

/// Each reader waits for the last value.
const LAST: u8 = 2;

impl World {
    fn new(bug: Bug) -> World {
        World {
            notifier: Notifier::new(),
            value: 0,
            writes: 0,
            is_changing: false,
            woken: Vec::new(),
            readers: [Reader::Start; READERS],
            bug,
        }
    }

    fn read(&self, id: usize) -> Option<Reader> {
        let look = |then| match self.value == LAST {
            true => Reader::Done,
            false => then,
        };
        Some(match self.readers[id] {
            Reader::Start if self.bug == Bug::VersionLast => look(Reader::Late),
            Reader::Start => Reader::Look(self.notifier.state()),
            Reader::Look(state) => look(Reader::Register(state)),
            Reader::Late => Reader::Register(self.notifier.state()),
            Reader::Register(state) => match self.notifier.register(id as u64, state.next()) {
                Registered::Waiting => Reader::Asleep,
                Registered::AlreadyMet => Reader::Start,
            },
            Reader::Asleep | Reader::Done => return None,
        })
    }
}

impl Machine for World {
    type Event = Event;
    type Output = ();

    fn step(&mut self, event: Event, _: &mut Vec<()>) -> Result<(), Disabled> {
        match event {
            Event::Write if self.writes < LAST && !self.is_changing => {
                self.writes += 1;
                let woken = &mut self.woken;
                self.notifier
                    .publish(|it| woken.push(it))
                    .expect("nobody closes it");
                match self.bug {
                    Bug::PublishFirst => self.is_changing = true,
                    _ => self.value += 1,
                }
            }
            Event::Change if self.is_changing => {
                self.is_changing = false;
                self.value += 1;
            }
            Event::Deliver if !self.woken.is_empty() => {
                let id = self.woken.remove(0) as usize;
                assert_eq!(self.readers[id], Reader::Asleep, "woken twice");
                self.readers[id] = Reader::Start;
            }
            Event::Read(id) => self.readers[id] = self.read(id).ok_or(Disabled)?,
            _ => return Err(Disabled),
        }
        Ok(())
    }
}

impl Explore for World {
    fn events(&self, out: &mut Vec<Event>) {
        out.extend([Event::Write, Event::Change, Event::Deliver]);
        out.extend((0..READERS).map(Event::Read));
    }

    fn quiet(&self) -> Result<(), &'static str> {
        match self.readers.iter().all(|it| *it == Reader::Done) {
            true => Ok(()),
            false => Err("a reader sleeps through the last value"),
        }
    }
}

impl Fair for World {
    type Class = Event;

    fn fairness(&self, event: &Event) -> Option<Event> {
        Some(*event)
    }

    fn strong(_: &Event) -> bool {
        false
    }
}

fn live(bug: Bug) -> Result<Stats, Error<World>> {
    klaw::checker(World::new(bug)).live(&[Property::eventually(
        "each reader sees the last value",
        |it: &World| it.readers.iter().all(|it| *it == Reader::Done),
    )])
}

#[test]
fn no_reader_misses_a_value() {
    let stats = live(Bug::None).unwrap_or_else(|error| panic!("{error}"));
    let end = klaw::checker(World::new(Bug::None)).find(|_, is_quiet| is_quiet);
    assert!(end.expect("no bound").is_some(), "nothing came to its end");
    println!("{stats:?}");
    klaw::checker(World::new(Bug::None))
        .audit()
        .exact()
        .check()
        .unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn a_wrong_order_is_found() {
    for bug in [Bug::VersionLast, Bug::PublishFirst] {
        let error = live(bug).expect_err("the bug passes");
        assert_eq!(
            error.rule(),
            Some("a reader sleeps through the last value"),
            "{error}"
        );
    }
}
