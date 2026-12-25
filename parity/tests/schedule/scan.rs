//! A schedule that looks at every step each time, which is slow and plain: what the one in Rattle has to do, with weights too, as `snek`'s
//! session has none. `run.rs` also compares it with that session, whose steps all weigh the same.

use crate::plan::{From, Plan, StepId};
use crate::session::Policy;
use std::collections::BTreeMap;

/// How far a step is, by the numbers of `rattle/snek_schedule/src/replay.rt`.
pub const WAITING: u8 = 1;
pub const LOOKING: u8 = 2;
pub const LACKING: u8 = 3;
pub const RUNNING: u8 = 4;
pub const REUSED: u8 = 5;
pub const PASSED: u8 = 6;
pub const REFUSED: u8 = 7;
pub const BROKEN: u8 = 8;
pub const MISSING: u8 = 9;
pub const BLOCKED: u8 = 10;

/// What the ledger has of a step that is so far.
pub fn ledger(mark: u8) -> u8 {
    match mark {
        REUSED | PASSED => 1,
        REFUSED | BROKEN => 2,
        MISSING => 3,
        _ => 0,
    }
}

struct Step {
    /// The steps that it reads from, and whether each declares the file.
    inputs: Vec<(usize, bool)>,
    rank: usize,
    weight: usize,
    is_reusable: bool,
}

pub struct Scan {
    steps: Vec<Step>,
    pub marks: Vec<u8>,
    policy: Policy,
    budget: usize,
}

impl Scan {
    pub fn new(
        plan: &Plan,
        ranks: &[usize],
        weights: &[usize],
        policy: Policy,
        budget: usize,
    ) -> Self {
        let places: BTreeMap<StepId, usize> = plan.steps().map(|it| it.0).zip(0..).collect();
        let step = |(at, (_, step)): (usize, (StepId, &crate::plan::Step))| {
            let from = |(path, from): (&String, &From)| match from {
                From::Step(id) => {
                    let outputs = &plan.step(*id).expect("a step").outputs;
                    Some((places[id], outputs.contains(path)))
                }
                _ => None,
            };
            Step {
                inputs: step.inputs.iter().filter_map(from).collect(),
                rank: ranks[at],
                weight: weights[at],
                is_reusable: step.kind.is_reusable(),
            }
        };
        let steps: Vec<Step> = plan.steps().enumerate().map(step).collect();
        Scan {
            marks: vec![WAITING; steps.len()],
            steps,
            policy,
            budget,
        }
    }

    /// Settles all that never can run, up to the first step to look up. Gives that, or else the best of those that could run, if it fits.
    pub fn next(&mut self) -> Option<(u8, usize)> {
        let mut best: Option<usize> = None;
        for at in 0..self.steps.len() {
            if ![WAITING, LACKING].contains(&self.marks[at]) {
                continue;
            }
            let inputs = &self.steps[at].inputs;
            let is_there = |from: usize| [REUSED, PASSED].contains(&self.marks[from]);
            let is_over = |from: usize| self.marks[from] >= REUSED;
            if inputs
                .iter()
                .any(|it| is_over(it.0) && !(is_there(it.0) && it.1))
            {
                self.marks[at] = BLOCKED;
            } else if inputs.iter().all(|it| is_over(it.0)) {
                let may_look = self.policy != Policy::Afresh && self.steps[at].is_reusable;
                if self.marks[at] == WAITING && may_look {
                    self.marks[at] = LOOKING;
                    return Some((1, at));
                }
                if self.policy == Policy::OnlyLook {
                    self.marks[at] = MISSING;
                } else if best.is_none_or(|it| self.steps[at].rank < self.steps[it].rank) {
                    best = Some(at);
                }
            }
        }
        let best = best.filter(|it| self.running() + self.weight(*it) <= self.budget)?;
        self.marks[best] = RUNNING;
        Some((2, best))
    }

    fn weight(&self, at: usize) -> usize {
        self.steps[at].weight.min(self.budget).max(1)
    }

    /// How much of the budget is in use.
    pub fn running(&self) -> usize {
        let runs = (0..self.steps.len()).filter(|it| self.marks[*it] == RUNNING);
        runs.map(|it| self.weight(it)).sum()
    }
}
