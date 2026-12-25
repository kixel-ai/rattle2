//! A run of `snek`'s session, with all that the Rattle is told of it and has to answer.

use crate::plan::{Kind, Plan, StepId};
use crate::session::{Ended, Found, Order, Outputs, Policy, Session, State, Toolchain};
use crate::simulate::{Random, file};
use crate::transcript::Transcript;
use std::collections::BTreeSet;

/// The numbers that `rattle/snek_schedule/src/replay.rt` has for how far a step is.
pub fn number(state: &State, is_run: bool, is_missed: bool) -> [u8; 2] {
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

/// How likely each thing is, as one in so many.
pub struct World {
    pub toolchain: Toolchain,
    pub policy: Policy,
    pub jobs: usize,
    pub cached: usize,
    pub failing: usize,
}

/// A run of `snek`'s session, with all that it was asked and told, and all that it answered.
pub struct Run<'a> {
    pub plan: &'a Plan,
    pub session: Session<'a>,
    pub transcript: Transcript<'a>,
    /// What the Rattle has to answer.
    pub wanted: Vec<u8>,
    /// Orders with no answer yet, and whether each is to run.
    pub busy: Vec<(StepId, bool)>,
    /// Steps that were looked up, and weren't there.
    pub missed: BTreeSet<StepId>,
}

pub fn started<'a>(plan: &'a Plan, world: &World) -> Transcript<'a> {
    let mut transcript = Transcript::new(plan, &world.toolchain);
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
    pub fn new(plan: &'a Plan, world: &World) -> Self {
        Run {
            plan,
            session: Session::new(plan, world.toolchain.clone(), world.policy, world.jobs),
            transcript: started(plan, world),
            wanted: Vec::new(),
            busy: Vec::new(),
            missed: BTreeSet::new(),
        }
    }

    pub fn place(&self, id: StepId) -> u16 {
        let at = self.plan.steps().position(|it| it.0 == id);
        u16::try_from(at.expect("a step")).expect("few steps")
    }

    /// Asks both for what is next, and says whether there was anything.
    pub fn next(&mut self) -> bool {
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

    pub fn state(&self, id: StepId) -> [u8; 2] {
        let is_run = self.busy.contains(&(id, true));
        number(self.session.state(id), is_run, self.missed.contains(&id))
    }

    /// Asks both how far all steps are.
    pub fn look_at_all(&mut self) {
        self.transcript.bytes.push(6);
        let all: Vec<u8> = self.plan.steps().flat_map(|it| self.state(it.0)).collect();
        self.wanted.extend(all);
    }

    /// Tells both what came of one order.
    pub fn answer(&mut self, world: &World, random: &mut Random) {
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

    /// What a step writes, which is the same only for the same inputs.
    pub fn outputs(&self, id: StepId) -> Outputs {
        let key = self.session.resolved(id).map(|it| it.key.to_string());
        let key = key.unwrap_or_default();
        let outputs = &self.plan.step(id).expect("a step").outputs;
        let made = |it: &String| (it.clone(), file(&format!("{it} {key}")));
        outputs.iter().map(made).collect()
    }
}
