//! Compares the schedule in Rattle with `snek`'s own: each order that they give, how far each answer brings a step, and how far all are.
//! Steps weigh the same or not, end in any order, fail, break or lack an output, and the cache has some of them.

extern crate alloc;

// `simulate.rs` finds these in `snek`, whose tests it belongs to.
use snek::{Digest, answers, ledger, plan, session};

#[path = "../ledger/plans.rs"]
mod plans;
mod run;
mod scan;
#[path = "../../../snek/src/simulate.rs"]
#[allow(dead_code, reason = "`snek`'s own tests use the rest")]
mod simulate;
#[path = "../ledger/transcript.rs"]
#[allow(dead_code, reason = "the ledger's test uses the rest")]
mod transcript;

use plan::{From, Plan, StepId};
use run::{Run, World, even, started};
use session::{Policy, State};
use simulate::{Random, toolchain};
use std::collections::BTreeMap;

const REFUSED: u8 = 255;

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

impl Run<'_> {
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

    /// Runs the plan to its end, and compares all. Gives the most that ran at once, and whether a step waited for its share.
    fn finish(
        mut self,
        world: &World,
        random: &mut Random,
        seen: &mut BTreeMap<&'static str, usize>,
    ) -> (usize, bool) {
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
        (self.most, self.has_waited)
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
                toolchain: toolchain(),
                policy: policies[if round % 4 == 3 { 2 } else { round % 2 }],
                jobs: 1 + random.below(5),
                cached: [2, 3, 12][random.below(3)],
                failing: [2, 10, 100][random.below(3)],
            };
            Run::new(plan, &world, &even(plan)).finish(&world, &mut random, &mut seen);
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

#[test]
fn weights_fill_the_budget() {
    let mut random = Random(2);
    let (mut waits, mut fulls, mut seen) = (0, 0, BTreeMap::new());
    for plan in &plans::plans() {
        for round in 0..24 {
            let wrong = wanting(plan, &mut random);
            let plan = if round % 6 == 5 { &wrong } else { plan };
            let budget = 1 + random.below(8);
            let world = World {
                toolchain: toolchain(),
                policy: [Policy::Reuse, Policy::Afresh][round % 2],
                jobs: budget,
                cached: [2, 3, 12][random.below(3)],
                failing: [4, 100][random.below(2)],
            };
            // One weighs nothing, and one more than all.
            let weights: Vec<usize> = plan.steps().map(|_| random.below(budget + 3)).collect();
            let (most, has_waited) =
                Run::new(plan, &world, &weights).finish(&world, &mut random, &mut seen);
            assert!(most <= budget);
            fulls += usize::from(most == budget);
            waits += usize::from(has_waited);
        }
    }
    assert!(waits > 100 && fulls > 100, "{waits} {fulls}");
    assert!(!seen.contains_key("hangs"), "{seen:?}");
}

/// `snek`'s session waits forever for a step that comes later, and for a place if no step may run. Its planner makes no such plan.
#[test]
fn what_would_never_end_is_refused() {
    let plan = &plans::plans()[0];
    let world = |jobs| World {
        toolchain: toolchain(),
        policy: Policy::Reuse,
        jobs,
        cached: 2,
        failing: 2,
    };
    let answers = |plan: &Plan, jobs| {
        let mut transcript = started(plan, &world(jobs), &even(plan));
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
