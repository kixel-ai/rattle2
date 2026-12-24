//! Compares the schedule in Rattle with `snek`'s own: each order that they give, how far each answer brings a step, and how far all are.
//! Steps end in any order, fail, break or lack an output, and the cache has some of them.

extern crate alloc;

// `simulate.rs` finds these in `snek`, whose tests it belongs to.
use snek::{Digest, answers, ledger, plan, session};

#[path = "../ledger/plans.rs"]
mod plans;
#[path = "../../../snek/src/simulate.rs"]
#[allow(dead_code, reason = "`snek`'s own tests use the rest")]
mod simulate;
#[path = "../ledger/transcript.rs"]
#[allow(dead_code, reason = "the ledger's test uses the rest")]
mod transcript;

use plan::{From, Kind, Plan, StepId};
use session::{Ended, Found, Order, Outputs, Policy, Session, State};
use simulate::{Random, file, toolchain};
use std::collections::{BTreeMap, BTreeSet};
use transcript::Transcript;

const REFUSED: u8 = 255;

/// The numbers that `rattle/snek_schedule/src/replay.rt` has for how far a step is.
fn number(state: &State, is_run: bool, is_missed: bool) -> [u8; 2] {
    let (mark, ledger) = match state {
        State::Waiting => (if is_missed { 3 } else { 1 }, 0),
        State::Busy => (if is_run { 4 } else { 2 }, 0),
        State::Reused(_) => (5, 1),
        State::Passed(_) => (6, 1),
        State::Refused => (7, 2),
        State::Broken(_) => (8, 2),
        State::Missing => (9, 3),
        State::Blocked => (10, 0),
        _ => panic!("a new state"),
    };
    [mark, ledger]
}

fn name(state: &State) -> &'static str {
    match state {
        State::Reused(_) => "reused",
        State::Passed(_) => "passed",
        State::Refused => "refused",
        State::Broken(_) => "broken",
        State::Missing => "missing",
        State::Blocked => "blocked",
        State::Waiting | State::Busy => "hangs",
        _ => "another",
    }
}

/// How likely each thing is, as one in so many.
struct World {
    policy: Policy,
    jobs: usize,
    cached: usize,
    failing: usize,
}

/// A run of `snek`'s session, with all that it was asked and told, and all that it answered.
struct Run<'a> {
    plan: &'a Plan,
    session: Session<'a>,
    transcript: Transcript<'a>,
    /// What the Rattle has to answer.
    wanted: Vec<u8>,
    /// Orders with no answer yet, and whether each is to run.
    busy: Vec<(StepId, bool)>,
    /// Steps that were looked up, and weren't there.
    missed: BTreeSet<StepId>,
}

fn started<'a>(plan: &'a Plan, world: &World) -> Transcript<'a> {
    let mut transcript = Transcript::new(plan, &toolchain());
    let kinds: BTreeSet<Kind> = plan.steps().map(|it| it.1.kind).collect();
    for (_, step) in plan.steps() {
        let rank = kinds.iter().position(|it| *it == step.kind);
        transcript.number(rank.expect("its own"));
        transcript.bytes.push(step.kind.is_reusable().into());
    }
    transcript.bytes.push(match world.policy {
        Policy::Reuse => 0,
        Policy::Afresh => 1,
        Policy::OnlyLook => 2,
    });
    transcript.number(world.jobs);
    transcript
}

impl<'a> Run<'a> {
    fn new(plan: &'a Plan, world: &World) -> Self {
        Run {
            plan,
            session: Session::new(plan, toolchain(), world.policy, world.jobs),
            transcript: started(plan, world),
            wanted: Vec::new(),
            busy: Vec::new(),
            missed: BTreeSet::new(),
        }
    }

    fn place(&self, id: StepId) -> u16 {
        let at = self.plan.steps().position(|it| it.0 == id);
        u16::try_from(at.expect("a step")).expect("few steps")
    }

    /// Asks both for what is next, and says whether there was anything.
    fn next(&mut self) -> bool {
        self.transcript.bytes.push(0);
        let (tag, id) = match self.session.next() {
            None => {
                self.wanted.push(0);
                return false;
            }
            Some(Order::Look(id, _)) => (1, id),
            Some(Order::Run(id, _)) => (2, id),
            _ => panic!("a new order"),
        };
        self.wanted.push(tag);
        self.wanted.extend(self.place(id).to_le_bytes());
        self.busy.push((id, tag == 2));
        true
    }

    fn state(&self, id: StepId) -> [u8; 2] {
        let is_run = self.busy.contains(&(id, true));
        number(self.session.state(id), is_run, self.missed.contains(&id))
    }

    /// Asks both how far all steps are.
    fn look_at_all(&mut self) {
        self.transcript.bytes.push(6);
        let all: Vec<u8> = self.plan.steps().flat_map(|it| self.state(it.0)).collect();
        self.wanted.extend(all);
    }

    /// Tells both what came of one order.
    fn answer(&mut self, world: &World, random: &mut Random) {
        let (id, is_run) = self.busy.swap_remove(random.below(self.busy.len()));
        let mut outputs = self.outputs(id);
        if random.below(12) == 0 {
            // It lacks one, or has one too many.
            if random.below(2) == 0 {
                outputs.pop_first();
            } else {
                outputs.insert("/more".to_owned(), file("more"));
            }
        }
        if is_run {
            let ended = match random.below(2 * world.failing) {
                0 => Ended::Refused,
                1 => Ended::Broken("no sandbox".to_owned()),
                _ => Ended::Passed(outputs),
            };
            self.transcript.bytes.push(match ended {
                Ended::Passed(_) => 3,
                Ended::Refused => 4,
                _ => 5,
            });
            self.transcript.id(id);
            if let Ended::Passed(files) = &ended {
                self.transcript.files(files);
            }
            self.session.ended(id, ended);
        } else {
            let found = match random.below(world.cached) {
                0 => Found::Whole(outputs),
                1 => Found::Damaged("cut".to_owned()),
                _ => Found::Nothing,
            };
            let is_whole = matches!(found, Found::Whole(_));
            self.transcript.bytes.push(if is_whole { 1 } else { 2 });
            self.transcript.id(id);
            if let Found::Whole(files) = &found {
                self.transcript.files(files);
            }
            self.session.found(id, found);
            if *self.session.state(id) == State::Waiting {
                self.missed.insert(id);
            }
        }
        let [mark, _] = self.state(id);
        self.wanted.push(mark);
    }

    fn outputs(&self, id: StepId) -> Outputs {
        let outputs = &self.plan.step(id).expect("a step").outputs;
        outputs.iter().map(|it| (it.clone(), file(it))).collect()
    }

    /// Tells only the Rattle something that it didn't ask for, which it has to refuse. `snek` would believe it.
    fn lie(&mut self, random: &mut Random) {
        let ids: Vec<StepId> = self.plan.steps().map(|it| it.0).collect();
        let id = ids[random.below(ids.len())];
        let as_run = random.below(2) == 0;
        if self.busy.contains(&(id, as_run)) {
            return;
        }
        let tag = if as_run {
            3 + random.below(3)
        } else {
            1 + random.below(2)
        };
        self.transcript.bytes.push(u8::try_from(tag).expect("few"));
        self.transcript.id(id);
        if tag == 1 || tag == 3 {
            let files = self.outputs(id);
            self.transcript.files(&files);
        }
        self.wanted.push(0);
    }

    /// Runs the plan to its end, and compares all.
    fn finish(
        mut self,
        world: &World,
        random: &mut Random,
        seen: &mut BTreeMap<&'static str, usize>,
    ) {
        loop {
            match random.below(16) {
                0 => self.look_at_all(),
                1 | 2 => self.lie(random),
                _ => {}
            }
            // It may as well ask later.
            if (self.busy.is_empty() || random.below(3) > 0) && self.next() {
                continue;
            }
            if self.busy.is_empty() {
                break;
            }
            self.answer(world, random);
        }
        self.look_at_all();
        // Nothing comes after the end.
        assert!(!self.next());
        for (id, _) in self.plan.steps() {
            *seen.entry(name(self.session.state(id))).or_default() += 1;
        }
        let out = snek_schedule::replay(&self.transcript.bytes);
        let at = out.iter().zip(&self.wanted).position(|(a, b)| a != b);
        assert!(out == self.wanted, "they differ at {at:?}");
    }
}

/// The plan with a step that also reads a file that its producer doesn't write.
fn wanting(plan: &Plan, random: &mut Random) -> Plan {
    let steps: Vec<_> = plan.steps().collect();
    let at = random.below(steps.len());
    let mut step = steps[at].1.clone();
    if at > 0 {
        let from = steps[random.below(at)].0;
        step.inputs.insert("/nowhere".to_owned(), From::Step(from));
    }
    plan.replaced(steps[at].0, step)
}

#[test]
fn both_give_the_same_orders() {
    let mut random = Random(1);
    let mut seen = BTreeMap::new();
    for plan in &plans::plans() {
        for round in 0..24 {
            let wrong = wanting(plan, &mut random);
            let plan = if round % 6 == 5 { &wrong } else { plan };
            let policies = [Policy::Reuse, Policy::Afresh, Policy::OnlyLook];
            let world = World {
                policy: policies[if round % 4 == 3 { 2 } else { round % 2 }],
                jobs: 1 + random.below(5),
                cached: [2, 3, 12][random.below(3)],
                failing: [2, 10, 100][random.below(3)],
            };
            Run::new(plan, &world).finish(&world, &mut random, &mut seen);
        }
    }
    for name in [
        "reused", "passed", "refused", "broken", "missing", "blocked",
    ] {
        assert!(
            seen.get(name).is_some_and(|it| *it > 200),
            "{name}: {seen:?}"
        );
    }
    assert!(!seen.contains_key("hangs"), "{seen:?}");
}

/// `snek`'s session waits forever for a step that comes later, and for a place if no step may run. Its planner makes no such plan.
#[test]
fn what_would_never_end_is_refused() {
    let plan = &plans::plans()[0];
    let world = |jobs| World {
        policy: Policy::Reuse,
        jobs,
        cached: 2,
        failing: 2,
    };
    let answers = |plan: &Plan, jobs| {
        let mut transcript = started(plan, &world(jobs));
        transcript.bytes.push(0);
        snek_schedule::replay(&transcript.bytes)
    };
    assert_eq!(answers(plan, 1), [1, 0, 0]);
    assert_eq!(answers(plan, 0), [REFUSED]);
    let steps: Vec<_> = plan.steps().collect();
    for from in [0, steps.len() - 1] {
        let mut step = steps[0].1.clone();
        let id = steps[from].0;
        step.inputs.insert("/late".to_owned(), From::Step(id));
        assert_eq!(answers(&plan.replaced(steps[0].0, step), 1), [REFUSED]);
    }
}
