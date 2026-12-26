//! A run of `snek`'s session, with all that the Rattle is told of it and has to answer.

use crate::plan::{Kind, Plan, Step, StepId};
use crate::scan::Scan;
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
    /// How much may run at once, by weight.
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
    /// Does the same in a plainer way.
    pub scan: Scan,
    /// Orders with no answer yet, and whether each is to run.
    pub busy: Vec<(StepId, bool)>,
    /// Steps that were looked up, and weren't there.
    pub missed: BTreeSet<StepId>,
    /// The most that ran at once, by weight.
    pub most: usize,
    /// Whether there was nothing to do while some of the budget was free.
    pub has_waited: bool,
}

/// The rank of each step's kind.
pub fn ranks(plan: &Plan) -> Vec<usize> {
    let kinds: BTreeSet<Kind> = plan.steps().map(|it| it.1.kind).collect();
    let rank = |kind| kinds.iter().position(|it| *it == kind).expect("its own");
    plan.steps().map(|it| rank(it.1.kind)).collect()
}

/// Weights with which each step takes one place.
pub fn even(plan: &Plan) -> Vec<usize> {
    vec![1; plan.steps().count()]
}

/// All that the Rattle reads before it is asked anything, with what each step weighs.
pub fn started<'a>(plan: &'a Plan, world: &World, weights: &[usize]) -> Transcript<'a> {
    let mut transcript = Transcript::new(plan, &world.toolchain);
    for (((_, step), rank), weight) in plan.steps().zip(ranks(plan)).zip(weights) {
        transcript.number(rank);
        transcript.number(*weight);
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
    pub fn new(plan: &'a Plan, world: &World, weights: &[usize]) -> Self {
        let weight = |step: &Step| {
            let at = plan.steps().position(|it| it.1 == step);
            weights[at.expect("a step")]
        };
        let toolchain = world.toolchain.clone();
        Run {
            plan,
            scan: Scan::new(plan, &ranks(plan), weights, world.policy, world.jobs),
            session: Session::weighted(plan, toolchain, world.policy, world.jobs, weight),
            transcript: started(plan, world, weights),
            wanted: Vec::new(),
            busy: Vec::new(),
            missed: BTreeSet::new(),
            most: 0,
            has_waited: false,
        }
    }

    pub fn place(&self, id: StepId) -> u16 {
        let at = self.plan.steps().position(|it| it.0 == id);
        u16::try_from(at.expect("a step")).expect("few steps")
    }

    /// Asks both for what is next, and says whether there was anything.
    pub fn next(&mut self) -> bool {
        self.transcript.bytes.push(0);
        let plain = self.scan.next();
        let (running, budget) = (self.scan.running(), self.scan.budget);
        self.most = self.most.max(running);
        self.has_waited |= plain.is_none() && running > 0 && running < budget;
        let (tag, id) = match self.session.next() {
            None => {
                assert_eq!(plain, None);
                self.wanted.push(0);
                return false;
            }
            Some(Order::Look(id, _)) => (1, id),
            Some(Order::Run(id, _)) => (2, id),
            _ => panic!("a new order"),
        };
        assert_eq!(plain, Some((tag, self.place(id).into())));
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
        let marks = self.scan.marks.iter();
        let plain: Vec<u8> = marks
            .flat_map(|it| [*it, crate::scan::ledger(*it)])
            .collect();
        assert_eq!(all, plain);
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
        let place = usize::from(self.place(id));
        self.scan.marks[place] = mark;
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
