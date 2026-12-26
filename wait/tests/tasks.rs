//! Checks every schedule of a few tasks on two threads with `klaw`. Its states hold the generated engine itself, and
//! each of the engine's calls is a step of its own, as is each wake that a call asks for.
//!
//! Producers push into a queue with room for one, and consumers pop from it. The last producer may close it.

use klaw::{Checker, Disabled, Error, Fair, Fairness, Machine, Property, Stats, Trace};
use rattle_wait::{Closed, Numbers, Poll, Registered, Scheduler, Wait};
use std::num::NonZeroUsize;

const THREADS: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Bug {
    None,
    /// Sleeps although registering said that the wait was over.
    IgnoreAlreadyMet,
    /// Loses the first wake of a call.
    DropWake,
    /// Loses a wake for a task that runs on the other thread.
    MissRunning,
    /// Polls again at once, instead of waiting.
    BusyPoll,
    /// Wakes every other task before it waits.
    WakeOthers,
    /// Is done with a number before it has pushed it.
    LoseNumber,
}

/// What a task does whenever it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Task {
    Producer { left: u8 },
    Consumer,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Then {
    /// The task has more to do.
    Again,
    Done,
    /// It called `register` or is about to.
    Wait(Wait),
    Park,
}

/// What a thread does next.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Thread {
    Idle,
    Poll(u64),
    /// Delivers these wakes one by one, and then goes on.
    Wake(u64, Vec<u64>, Then),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct World {
    numbers: Numbers,
    scheduler: Scheduler,
    tasks: Vec<Task>,
    /// What each task registered last, until it runs again.
    waits: Vec<Option<Wait>>,
    threads: [Thread; THREADS],
    /// How many of each number have to be popped still.
    owed: Vec<u8>,
    is_doubled: bool,
    closes: bool,
    bug: Bug,
}

impl World {
    fn new(producers: usize, pushes: u8, consumers: usize, closes: bool, bug: Bug) -> World {
        let scheduler = Scheduler::new();
        let mut tasks = vec![Task::Producer { left: pushes }; producers];
        tasks.extend(vec![Task::Consumer; consumers]);
        for id in 0..tasks.len() as u64 {
            assert_eq!(scheduler.spawn(), Some(id));
        }
        World {
            numbers: Numbers::new(NonZeroUsize::MIN),
            scheduler,
            waits: vec![None; tasks.len()],
            tasks,
            threads: [Thread::Idle, Thread::Idle],
            owed: vec![pushes; producers],
            is_doubled: false,
            closes,
            bug,
        }
    }

    /// Is every thread idle, with no task for it?
    fn is_at_rest(&self) -> bool {
        self.threads.iter().all(|it| *it == Thread::Idle) && self.scheduler.clone().next().is_none()
    }

    fn has_number(&self) -> bool {
        matches!(self.numbers.clone().poll_pop(|_| ()), Poll::Ready(Some(_)))
    }

    fn is_delivered(&self) -> bool {
        self.owed.iter().all(|it| *it == 0)
    }

    fn poll(&mut self, id: u64) -> (Vec<u64>, Then) {
        let mut woken = Vec::new();
        let last = self
            .tasks
            .iter()
            .filter(|it| matches!(it, Task::Producer { .. }))
            .count()
            == 1;
        let task = &mut self.tasks[id as usize];
        let then = match task {
            Task::Producer { left: 0 } => {
                *task = Task::Done;
                if last && self.closes {
                    self.numbers.close(|it| woken.push(it));
                }
                Then::Done
            }
            Task::Producer { left } => match self.numbers.poll_push(id, |it| woken.push(it)) {
                Poll::Ready(Ok(())) => {
                    *left -= 1;
                    Then::Again
                }
                Poll::Ready(Err(Closed)) => unreachable!("only the last producer closes it"),
                Poll::Pending(wait) => {
                    if self.bug == Bug::LoseNumber {
                        *left -= 1;
                    }
                    Then::Wait(wait)
                }
            },
            Task::Consumer => match self.numbers.poll_pop(|it| woken.push(it)) {
                Poll::Ready(Some(number)) => {
                    match self.owed[number as usize].checked_sub(1) {
                        Some(left) => self.owed[number as usize] = left,
                        None => self.is_doubled = true,
                    }
                    Then::Again
                }
                Poll::Ready(None) => {
                    *task = Task::Done;
                    Then::Done
                }
                Poll::Pending(wait) => Then::Wait(wait),
            },
            Task::Done => unreachable!("a finished task ran"),
        };
        (woken, then)
    }

    /// This thread wakes a task, which may run on the other one.
    fn wake(&self, thread: usize, id: u64) {
        let other = &self.threads[1 - thread];
        let is_missed = matches!(other, Thread::Poll(it) | Thread::Wake(it, ..) if *it == id);
        if !(is_missed && self.bug == Bug::MissRunning) {
            self.scheduler.wake(id);
        }
    }

    /// The next of what a thread has to do, once it has no wakes left to deliver.
    fn then(&mut self, id: u64, then: Then) -> Thread {
        match then {
            Then::Again => Thread::Wake(id, vec![id], Then::Park),
            Then::Done => {
                self.scheduler.finish(id);
                Thread::Idle
            }
            Then::Wait(_) if self.bug == Bug::BusyPoll => Thread::Wake(id, vec![id], Then::Park),
            Then::Wait(wait) => match self.numbers.register(id, wait) {
                Registered::AlreadyMet if self.bug != Bug::IgnoreAlreadyMet => {
                    Thread::Wake(id, vec![id], Then::Park)
                }
                _ => {
                    self.waits[id as usize] = Some(wait);
                    let mut others = Vec::new();
                    if self.bug == Bug::WakeOthers {
                        let all = 0..self.tasks.len() as u64;
                        others.extend(all.filter(|it| *it != id));
                    }
                    Thread::Wake(id, others, Then::Park)
                }
            },
            Then::Park => {
                self.scheduler.park(id);
                Thread::Idle
            }
        }
    }

    fn apply(&mut self, thread: usize) -> Result<(), Disabled> {
        self.threads[thread] = match self.threads[thread].clone() {
            Thread::Idle => {
                let id = self.scheduler.next().ok_or(Disabled)?;
                if self.waits[id as usize].take().is_some() {
                    // A wake from elsewhere leaves it registered.
                    self.numbers.cancel(id);
                }
                Thread::Poll(id)
            }
            Thread::Poll(id) => {
                let (mut woken, then) = self.poll(id);
                if self.bug == Bug::DropWake && !woken.is_empty() {
                    woken.remove(0);
                }
                Thread::Wake(id, woken, then)
            }
            Thread::Wake(id, mut woken, then) if !woken.is_empty() => {
                self.wake(thread, woken.remove(0));
                Thread::Wake(id, woken, then)
            }
            Thread::Wake(id, _, then) => self.then(id, then),
        };
        Ok(())
    }
}

impl Machine for World {
    /// The thread that takes its next step.
    type Event = usize;

    fn step(&self, thread: usize, cx: &mut klaw::Step<'_, Self>) -> Result<(), Disabled> {
        let mut next = self.clone();
        next.apply(thread)?;
        cx.replace(next);
        Ok(())
    }

    fn invariant(&self) -> Result<(), &'static str> {
        if self.is_doubled {
            return Err("a number is popped once");
        }
        if !self.is_at_rest() {
            return Ok(());
        }
        // Each sleeps, so nobody else will find out.
        for (id, wait) in self.waits.iter().enumerate() {
            let Some(wait) = wait else { continue };
            if self.numbers.clone().register(id as u64, *wait) == Registered::AlreadyMet {
                return Err("nobody sleeps through what it waits for");
            }
        }
        Ok(())
    }

    fn events(&self, out: &mut Vec<usize>) {
        out.extend(0..THREADS);
    }

    fn quiet(&self) -> Result<(), &'static str> {
        let is_finished = |it: &Task| *it == Task::Done || (!self.closes && *it == Task::Consumer);
        match self.is_delivered() && self.tasks.iter().all(is_finished) {
            true => Ok(()),
            false => Err("whoever has work left isn't asleep"),
        }
    }
}

impl Fair for World {
    type Class = usize;

    /// The machine goes on with each thread that can go on.
    fn fairness(&self, thread: &usize, _: &Self, out: &mut Vec<Fairness<usize>>) {
        out.push(Fairness::Weak(*thread));
    }
}

fn check(world: World) -> Result<Stats, Error<Trace<World>>> {
    klaw::checker(world)
        .fingerprint()
        .check()
        .map(|report| report.stats)
}

fn live(checker: Checker<World>) -> Result<Stats, Error<Trace<World>>> {
    checker
        .fingerprint()
        .live(&[
            Property::eventually("every number arrives", World::is_delivered),
            Property::settles("the threads come to rest", World::is_at_rest),
            Property::leads_to(
                "whatever is queued is popped",
                World::has_number,
                |it: &World| !it.has_number(),
            ),
        ])
        .map(|report| report.stats)
}

#[test]
#[cfg_attr(miri, ignore = "too many schedules")]
fn every_schedule_delivers() {
    for closes in [true, false] {
        for (producers, pushes, consumers) in [(1, 2, 1), (1, 2, 2), (2, 1, 1), (2, 1, 2)] {
            let world = World::new(producers, pushes, consumers, closes, Bug::None);
            let stats = check(world.clone()).unwrap_or_else(|error| panic!("{error}"));
            assert!(stats.quiet > 0, "nothing came to its end");
            let lively = live(klaw::checker(world)).unwrap_or_else(|error| panic!("{error}"));
            assert_eq!(lively.distinct, stats.distinct);
            println!("{producers}x{pushes} to {consumers}, closes: {closes}: {stats:?}");
        }
    }
}

#[test]
fn the_model_is_sound() {
    klaw::checker(World::new(1, 1, 1, true, Bug::None))
        .audit()
        .check()
        .unwrap_or_else(|error| panic!("{error}"));
}

/// The schedules that the rules are about do happen.
#[test]
fn the_races_are_reached() {
    let world = World::new(1, 2, 2, true, Bug::None);
    let is_stale = |it: &World| {
        it.threads.iter().any(|thread| match thread {
            Thread::Wake(id, woken, Then::Wait(wait)) if woken.is_empty() => {
                it.numbers.clone().register(*id, *wait) == Registered::AlreadyMet
            }
            _ => false,
        })
    };
    let found = klaw::checker(world.clone()).find(is_stale);
    assert!(found.expect("no bound").is_some(), "no stale wait");

    let is_early = |it: &World| {
        it.threads.iter().enumerate().any(|(at, thread)| match thread {
            Thread::Wake(_, woken, _) => woken.iter().any(
                |id| matches!(&it.threads[1 - at], Thread::Wake(other, _, Then::Park) if other == id),
            ),
            _ => false,
        })
    };
    let found = klaw::checker(world).find(is_early);
    assert!(
        found.expect("no bound").is_some(),
        "no wake before the park"
    );
}

#[track_caller]
fn assert_rule(found: Result<Stats, Error<Trace<World>>>, rule: &str) {
    match found {
        Ok(stats) => panic!("the bug passes: {stats:?}"),
        Err(error) => assert_eq!(error.rule(), Some(rule), "{error}"),
    }
}

#[test]
#[cfg_attr(miri, ignore = "too many schedules")]
fn lost_wakes_are_found() {
    let world = |bug| World::new(1, 2, 2, true, bug);
    let asleep = "nobody sleeps through what it waits for";
    assert_rule(check(world(Bug::IgnoreAlreadyMet)), asleep);
    // The engine has forgotten these waiters, so only what is left undone shows it.
    assert_rule(check(world(Bug::DropWake)), asleep);
    assert_rule(check(world(Bug::MissRunning)), asleep);
    assert_rule(
        check(world(Bug::LoseNumber)),
        "whoever has work left isn't asleep",
    );
}

/// No state of these is wrong, but some schedule never ends.
#[test]
#[cfg_attr(miri, ignore = "too many schedules")]
fn livelocks_are_found() {
    for bug in [Bug::BusyPoll, Bug::WakeOthers] {
        let world = World::new(1, 1, 2, false, bug);
        assert_rule(live(klaw::checker(world)), "the threads come to rest");
    }
}
