use crate::{Event, Node, Order, Random, World};
use std::cell::Cell;
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind, set_hook, take_hook};
use std::sync::Once;

/// How a random schedule goes.
#[derive(Clone, Copy, Debug)]
pub struct Schedule {
    /// How many steps the adversary has at most. It ends before if nothing goes on.
    pub steps: usize,
    /// How many steps all may take after that to come to rest, without another fault.
    pub settle: usize,
    /// One in so many packets is lost, and one in so many repeated, as far as [`Faults`](crate::Faults) allow. 0 is never.
    pub trouble: u64,
    /// One in so many steps has another fault. 0 is never.
    pub rare: u64,
    /// The most time that passes in a step, unless nobody has something to do before the next deadline.
    pub tick: u64,
    /// How often a trace that failed is run again to make it short.
    pub shrinks: usize,
}

/// What is wrong if all is well but doesn't come to rest.
const LONG: &str = "it goes on for long without a fault";
const PANICKED: &str = "it panicked";

thread_local! {
    static IS_QUIET: Cell<bool> = const { Cell::new(false) };
}

/// Calls this without a word of its panics, as the same one comes back for each trace that is tried.
fn quietly<T>(act: impl FnOnce() -> T) -> T {
    static HOOK: Once = Once::new();
    HOOK.call_once(|| {
        let before = take_hook();
        set_hook(Box::new(move |it| {
            if !IS_QUIET.get() {
                before(it);
            }
        }));
    });
    IS_QUIET.set(true);
    let result = act();
    IS_QUIET.set(false);
    result
}

/// Runs random schedules of the world that `make` gives for a seed.
pub struct Seeded<F> {
    make: F,
    schedule: Schedule,
}

/// A schedule that breaks a rule.
#[derive(Clone, Debug)]
pub struct Failure<A> {
    /// Which seed found it.
    pub seed: u64,
    /// The rule.
    pub rule: &'static str,
    /// What happened, without what doesn't matter. [`replay`] does it again.
    pub trace: Vec<Event<A>>,
    /// How many steps it had at first.
    pub before: usize,
}

impl<A: fmt::Debug> fmt::Display for Failure<A> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Failure {
            seed,
            rule,
            trace,
            before,
        } = self;
        writeln!(to, "seed {seed}: {rule}")?;
        writeln!(to, "after {} of {before} steps:", trace.len())?;
        trace.iter().try_for_each(|it| writeln!(to, "    {it:?},"))
    }
}

/// What a schedule picks its steps by.
struct Picker<'a> {
    random: &'a mut Random,
    trouble: u64,
    rare: u64,
    tick: u64,
}

impl Picker<'_> {
    fn is_one_in(&mut self, many: u64) -> bool {
        many > 0 && self.random.one_in(many)
    }

    /// The next step, unless there is none of the kind that it picked.
    fn pick<N: Node>(&mut self, world: &World<N>) -> Option<Event<N::Action>> {
        if self.is_one_in(self.rare) {
            let mut others = Vec::new();
            world.others(&mut others);
            others.extend((0..world.nodes.len()).map(Event::FireTimer));
            return self.random.pick(&others).cloned();
        }
        let node = self.random.below(world.nodes.len() as u64) as usize;
        match self.random.below(4) {
            0 | 1 => world.sample(node, self.random),
            2 => {
                let ways: Vec<_> = world.fabric.ways().collect();
                let (from, to, count) = *self.random.pick(&ways)?;
                let is_any = world.fabric.order() == Order::Any;
                // One that overtakes others is trouble too.
                let nth = if is_any || self.is_one_in(self.trouble) {
                    self.random.below(count as u64) as usize
                } else {
                    0
                };
                Some(if self.is_one_in(self.trouble) {
                    Event::Drop { from, to, nth }
                } else if self.is_one_in(self.trouble) {
                    Event::Duplicate { from, to, nth }
                } else {
                    Event::Deliver { from, to, nth }
                })
            }
            _ => match world.fires(node) {
                Some((_, false)) => Some(Event::FireTimer(node)),
                _ if self.tick == 0 => None,
                _ => {
                    let by = 1 + self.random.below(self.tick);
                    Some(Event::Pass(world.until_next().map_or(by, |it| by.min(it))))
                }
            },
        }
    }
}

/// Goes on without another fault until nothing does, in an order that is always the same.
fn settle<N: Node>(world: &mut World<N>, steps: usize) -> Result<(), &'static str> {
    let random = &mut Random::new(0);
    let mut picker = Picker {
        random,
        trouble: 0,
        rare: 0,
        tick: 0,
    };
    let mut others = Vec::new();
    for _ in 0..steps {
        others.clear();
        world.others(&mut others);
        others.retain(|it| world.is_owed(it));
        for it in others.drain(..) {
            if world.step(it).is_ok() {
                world.rules()?;
            }
        }
        let picked = picker.pick(world).filter(|it| world.is_owed(it));
        if picked.is_some_and(|it| world.step(it).is_ok()) {
            world.rules()?;
        } else if !world.goes_on() {
            return world.quiet();
        }
    }
    Err(LONG)
}

/// Does these steps again, without those that can't happen, and has all come to rest after them, in at most `settle` more. Gives the
/// world, or the rule that it breaks. This is how a trace that [`Seeded::run`] printed becomes a test.
pub fn replay<N: Node>(
    mut world: World<N>,
    trace: &[Event<N::Action>],
    settle: usize,
) -> Result<World<N>, &'static str> {
    world.rules()?;
    for event in trace {
        if world.step(event.clone()).is_ok() {
            world.rules()?;
        }
    }
    self::settle(&mut world, settle)?;
    Ok(world)
}

impl<N: Node, F: Fn(u64) -> World<N>> Seeded<F> {
    /// `make` has to give the same world for the same seed.
    pub fn new(schedule: Schedule, make: F) -> Seeded<F> {
        Seeded { make, schedule }
    }

    /// Has the adversary do its steps, and says which happened. Stops at the first broken rule.
    fn attack(&self, seed: u64, steps: usize, trace: &mut Vec<Event<N::Action>>) -> World<N> {
        let mut world = (self.make)(seed);
        // The world has the seed itself.
        let random = &mut Random::new(seed ^ 0x5eed);
        let mut picker = Picker {
            random,
            trouble: self.schedule.trouble,
            rare: self.schedule.rare,
            tick: self.schedule.tick,
        };
        for _ in 0..steps {
            let event = picker.pick(&world);
            let is_idle = matches!(event, None | Some(Event::Pass(_)));
            if is_idle && !world.goes_on() {
                break;
            }
            let Some(event) = event else { continue };
            trace.push(event.clone());
            if world.step(event).is_err() {
                trace.pop();
            } else if world.rules().is_err() {
                break;
            }
        }
        world
    }

    /// The world of a seed after so many steps, wherever that is.
    pub fn midway(&self, seed: u64, steps: usize) -> World<N> {
        self.attack(seed, steps, &mut Vec::new())
    }

    fn rule(&self, seed: u64, trace: &[Event<N::Action>]) -> Option<&'static str> {
        let run = || replay((self.make)(seed), trace, self.schedule.settle).err();
        quietly(|| catch_unwind(AssertUnwindSafe(run))).unwrap_or(Some(PANICKED))
    }

    /// Runs the schedule of a seed. Gives the world once nothing goes on in it, or a short trace to what went wrong.
    ///
    /// Where a panic can't be caught, as in WebAssembly, it ends the test instead.
    pub fn run(&self, seed: u64) -> Result<World<N>, Failure<N::Action>> {
        let mut trace = Vec::new();
        let run = || {
            let mut world = self.attack(seed, self.schedule.steps, &mut trace);
            world.rules()?;
            settle(&mut world, self.schedule.settle)?;
            Ok(world)
        };
        let result = catch_unwind(AssertUnwindSafe(run));
        let rule = match result.unwrap_or(Err(PANICKED)) {
            Ok(world) => return Ok(world),
            Err(rule) => rule,
        };
        let before = trace.len();
        Err(Failure {
            seed,
            rule,
            trace: self.shrink(seed, rule, trace),
            before,
        })
    }

    /// Leaves out ever smaller parts, as long as the same rule breaks.
    fn shrink(
        &self,
        seed: u64,
        rule: &'static str,
        mut trace: Vec<Event<N::Action>>,
    ) -> Vec<Event<N::Action>> {
        let mut left = self.schedule.shrinks;
        let mut size = trace.len();
        while size > 0 {
            let before = trace.len();
            let mut at = 0;
            while at < trace.len() {
                if left == 0 {
                    return trace;
                }
                left -= 1;
                let mut without = trace.clone();
                without.drain(at..trace.len().min(at + size));
                if self.rule(seed, &without) == Some(rule) {
                    trace = without;
                } else {
                    at += size;
                }
            }
            // One that didn't matter before may do so no more.
            size = if size == 1 && trace.len() < before {
                1
            } else {
                size / 2
            };
        }
        let mut merged: Vec<Event<N::Action>> = Vec::new();
        for event in &trace {
            match (merged.last_mut(), event) {
                (Some(Event::Pass(before)), Event::Pass(by)) => *before += by,
                _ => merged.push(event.clone()),
            }
        }
        match self.rule(seed, &merged) == Some(rule) {
            true => merged,
            false => trace,
        }
    }
}
