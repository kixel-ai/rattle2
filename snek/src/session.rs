//! Runs a plan without running anything: says which step to look up or run next, and takes how that went.

use crate::Digest;
use crate::plan::{From, Kind, Plan, Step, StepId};
use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

#[cfg(test)]
mod test;

/// The hashes of what a step wrote, by the path in its sandbox.
pub type Outputs = BTreeMap<String, Digest>;

/// All that every step uses, whose names go into each key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toolchain {
    /// The compiler's own hash.
    pub compiler: Digest,
    /// The pinned hash of the proven standard library.
    pub stdlib: String,
    /// The pinned commit of Rattle's checkout, for the steps that see it.
    pub checkout: String,
    /// The worker used for non-proof steps.
    pub worker: Digest,
    /// The host compiler versions used by image steps.
    pub image_tools: Digest,
    /// What starts a step and brings back its outputs, with the tools that it sees.
    pub sandbox: Digest,
}

impl Toolchain {
    /// What AnTT's cache for trials depends on. The worker only starts the compiler for one, so another build of `snek` keeps it.
    pub fn trials(&self) -> Digest {
        Digest::of_parts([
            b"snek trial 1".as_slice(),
            self.compiler.as_bytes(),
            self.stdlib.as_bytes(),
            self.sandbox.as_bytes(),
        ])
    }

    /// What it is for this step.
    pub fn digest(&self, step: &Step) -> Digest {
        let checkout = if step.has_checkout {
            self.checkout.as_str()
        } else {
            ""
        };
        let mut parts = vec![
            b"snek 1".as_slice(),
            self.compiler.as_bytes(),
            self.stdlib.as_bytes(),
            checkout.as_bytes(),
            self.sandbox.as_bytes(),
        ];
        let direct_axioms = step.command.first().is_some_and(|it| it == "axioms");
        if !crate::ledger::is_proof_command(step, true) && !direct_axioms {
            parts.push(self.worker.as_bytes());
        }
        if step.kind.serves_foreign() && step.command.len() == 1 {
            parts.push(self.image_tools.as_bytes());
        }
        let sandbox = Digest::of_parts(parts);
        Digest::of_parts([
            b"snek 1".as_slice(),
            self.compiler.as_bytes(),
            self.stdlib.as_bytes(),
            checkout.as_bytes(),
            sandbox.as_bytes(),
        ])
    }
}

/// A step with everything that decides what it writes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Resolved {
    /// The compiler, the standard library and the sandbox.
    pub toolchain: Digest,
    /// Its command, and which outputs are taken.
    pub command: Digest,
    /// The files that it reads.
    pub inputs: Outputs,
    /// The hash of all of these.
    pub key: Digest,
}

fn resolve(toolchain: &Toolchain, step: &Step, inputs: Outputs) -> Resolved {
    let toolchain = toolchain.digest(step);
    let words = |list: &[String]| Digest::of_parts(list.iter().map(|it| it.as_bytes()));
    let (command, outputs) = (words(&step.command), words(&step.outputs));
    let command = Digest::of_parts([command.as_bytes(), outputs.as_bytes()]);
    let files = inputs
        .iter()
        .flat_map(|it| [it.0.as_bytes(), it.1.as_bytes()]);
    let files = Digest::of_parts(files);
    let key = Digest::of_parts([toolchain.as_bytes(), command.as_bytes(), files.as_bytes()]);
    Resolved {
        toolchain,
        command,
        inputs,
        key,
    }
}

/// Which steps may reuse what an earlier run made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    /// Any may.
    Reuse,
    /// None may.
    Afresh,
    /// None runs, so what isn't there is missing.
    OnlyLook,
}

/// What to do next.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Order {
    /// Look for what this step made before, by its key.
    Look(StepId, Resolved),
    /// Run it.
    Run(StepId, Resolved),
}

/// What the cache has for a key.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Found {
    /// Its outputs, each checked against its hash.
    Whole(Outputs),
    /// No entry.
    Nothing,
    /// An entry that isn't what was written, and why. It is as good as none.
    Damaged(String),
}

/// How a step ended.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Ended {
    /// Its command passed, and these are all its outputs.
    Passed(Outputs),
    /// Its command failed.
    Refused,
    /// It gave no answer, as its sandbox didn't start or finish.
    Broken(String),
}

/// How far a step has come.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum State {
    /// It waits for its inputs or for its turn.
    Waiting,
    /// It is being looked up or run.
    Busy,
    /// Its outputs come from an earlier run.
    Reused(Outputs),
    /// It ran now, and passed.
    Passed(Outputs),
    /// It ran now, and its command failed.
    Refused,
    /// It ran now, and gave no answer.
    Broken(String),
    /// It would have to run.
    Missing,
    /// One that it needs didn't pass.
    Blocked,
}

#[derive(Debug)]
struct Progress {
    state: State,
    /// How many of its inputs from other steps aren't there yet. One that can't come any more counts forever.
    remaining: usize,
    /// How much of the budget it takes while it runs.
    weight: usize,
    resolved: Option<Resolved>,
    /// Its entry was looked up, and wasn't there.
    is_missed: bool,
    damage: Option<String>,
}

/// A plan on its way.
///
/// Each step and each input is handled once, when it can go on, so that a run takes about as long as the plan is large.
#[derive(Debug)]
pub struct Session<'a> {
    plan: &'a Plan,
    toolchain: Toolchain,
    policy: Policy,
    /// How much the steps that run at once may weigh.
    budget: usize,
    running: usize,
    progress: Vec<Progress>,
    /// By the step that writes them, the steps that wait for its outputs, with the path of each.
    waiters: Vec<Vec<(StepId, &'a str)>>,
    /// Those with all inputs that the cache may have.
    unseen: BTreeSet<StepId>,
    /// Those that will never run: `OnlyLook` allows no run, or an input can't come any more.
    lost: BTreeSet<StepId>,
    /// Those that can run. The kinds are in the order in which others wait for them.
    ready: BTreeSet<(Kind, StepId)>,
    forced: BTreeSet<StepId>,
}

impl<'a> Session<'a> {
    /// Starts a plan, of which this many steps may run at once.
    pub fn new(plan: &'a Plan, toolchain: Toolchain, policy: Policy, jobs: usize) -> Self {
        Session::weighted(plan, toolchain, policy, jobs, |_| 1)
    }

    /// Starts a plan whose running steps may together weigh as much as the budget. One that weighs more runs alone.
    ///
    /// The first step in turn waits until it fits, and no lighter one overtakes it. So a heavy one can't starve.
    pub fn weighted(
        plan: &'a Plan,
        toolchain: Toolchain,
        policy: Policy,
        budget: usize,
        weight: impl Fn(&Step) -> usize,
    ) -> Self {
        let mut session = Session {
            plan,
            toolchain,
            policy,
            budget,
            running: 0,
            progress: Vec::new(),
            waiters: plan.steps().map(|_| Vec::new()).collect(),
            unseen: BTreeSet::new(),
            lost: BTreeSet::new(),
            ready: BTreeSet::new(),
            forced: BTreeSet::new(),
        };
        for (id, step) in plan.steps() {
            let mut remaining = 0_usize;
            for (path, from) in &step.inputs {
                let From::Step(maker) = from else { continue };
                remaining = remaining.saturating_add(1);
                match session.waiters.get_mut(maker.0) {
                    Some(it) => it.push((id, path)),
                    None => {
                        session.lost.insert(id);
                    }
                }
            }
            session.progress.push(Progress {
                state: State::Waiting,
                remaining,
                weight: weight(step).min(budget).max(1),
                resolved: None,
                is_missed: false,
                damage: None,
            });
        }
        for (id, _) in plan.steps() {
            if session.has_inputs(id) {
                session.resolve(id);
            }
        }
        session
    }

    /// What can start now, or nothing until something ends. If nothing is on its way either, the plan is over.
    #[expect(
        clippy::should_implement_trait,
        reason = "it may give more after it gave nothing"
    )]
    pub fn next(&mut self) -> Option<Order> {
        let unseen = self.unseen.first().copied();
        // Only up to that step, so that each call says the same of all as `rattle/snek_schedule`, which goes over them in order.
        while let Some(id) = self.lost.first().copied()
            && unseen.is_none_or(|it| id < it)
        {
            self.lost.remove(&id);
            let state = match self.has_inputs(id) {
                true => State::Missing,
                false => State::Blocked,
            };
            self.settle(id, state);
        }
        if let Some(id) = unseen {
            self.unseen.remove(&id);
            self.set(id, State::Busy);
            return Some(Order::Look(id, self.resolved(id)?.clone()));
        }
        let (kind, id) = self.ready.first().copied()?;
        let running = self.running.saturating_add(self.weight(id));
        if running > self.budget {
            return None;
        }
        self.running = running;
        self.ready.remove(&(kind, id));
        self.set(id, State::Busy);
        Some(Order::Run(id, self.resolved(id)?.clone()))
    }

    /// Takes what the cache has for a step.
    pub fn found(&mut self, id: StepId, found: Found) {
        let state = match found {
            Found::Whole(outputs) if self.has_all(id, &outputs) => State::Reused(outputs),
            Found::Whole(_) => return self.miss(id, Some("it lacks an output".to_owned())),
            Found::Nothing => return self.miss(id, None),
            Found::Damaged(why) => return self.miss(id, Some(why)),
        };
        self.settle(id, state);
    }

    /// Takes how a step ended.
    pub fn ended(&mut self, id: StepId, ended: Ended) {
        self.running = self.running.saturating_sub(self.weight(id));
        let state = match ended {
            Ended::Passed(outputs) if self.has_all(id, &outputs) => State::Passed(outputs),
            Ended::Passed(_) => State::Broken("it lacks an output".to_owned()),
            Ended::Refused => State::Refused,
            Ended::Broken(why) => State::Broken(why),
        };
        self.settle(id, state);
    }

    /// How far a step has come.
    pub fn state(&self, id: StepId) -> &State {
        self.progress
            .get(id.0)
            .map_or(&State::Blocked, |it| &it.state)
    }

    /// What its key was made of, once all of that was known.
    pub fn resolved(&self, id: StepId) -> Option<&Resolved> {
        self.progress.get(id.0)?.resolved.as_ref()
    }

    /// What was wrong with its entry in the cache.
    pub fn damage(&self, id: StepId) -> Option<&str> {
        self.progress.get(id.0)?.damage.as_deref()
    }

    /// The hashes of what a step that passed wrote, now or before.
    pub fn outputs(&self, id: StepId) -> Option<&Outputs> {
        match self.state(id) {
            State::Reused(outputs) | State::Passed(outputs) => Some(outputs),
            _ => None,
        }
    }

    /// What runs the steps.
    pub fn toolchain(&self) -> &Toolchain {
        &self.toolchain
    }

    /// Which steps may reuse what an earlier run made.
    pub fn policy(&self) -> Policy {
        self.policy
    }

    /// The weighted budget chosen when this session was created.
    pub fn budget(&self) -> usize {
        self.budget
    }

    /// Forces a reusable step to run while leaving all other cached steps alone.
    pub fn rerun(&mut self, id: StepId) {
        self.forced.insert(id);
        self.unseen.remove(&id);
        if self.resolved(id).is_some() {
            self.miss(id, None);
        }
    }

    /// Whether the runner may look up this step in its cache.
    pub fn is_reusable(&self, id: StepId) -> bool {
        self.plan
            .step(id)
            .is_some_and(|step| step.kind.is_reusable() && !self.forced.contains(&id))
    }

    /// Whether this step was explicitly forced to run despite a reusable cache entry.
    pub fn is_forced(&self, id: StepId) -> bool {
        self.forced.contains(&id)
    }

    /// The plan.
    pub fn plan(&self) -> &'a Plan {
        self.plan
    }

    fn set(&mut self, id: StepId, state: State) {
        if let Some(it) = self.progress.get_mut(id.0) {
            it.state = state;
        }
    }

    fn miss(&mut self, id: StepId, damage: Option<String>) {
        if let Some(it) = self.progress.get_mut(id.0) {
            (it.is_missed, it.damage, it.state) = (true, damage, State::Waiting);
        }
        self.enqueue(id);
    }

    fn has_all(&self, id: StepId, outputs: &Outputs) -> bool {
        let step = self.plan.step(id);
        step.is_some_and(|it| {
            it.outputs.len() == outputs.len()
                && it.outputs.iter().all(|path| outputs.contains_key(path))
        })
    }

    fn weight(&self, id: StepId) -> usize {
        self.progress.get(id.0).map_or(1, |it| it.weight)
    }

    fn has_inputs(&self, id: StepId) -> bool {
        self.progress.get(id.0).is_some_and(|it| it.remaining == 0)
    }

    /// Notes how a step ended, and tells those that wait for it.
    fn settle(&mut self, id: StepId, state: State) {
        self.set(id, state);
        let waiters = self.waiters.get_mut(id.0).map(core::mem::take);
        for (waiter, path) in waiters.unwrap_or_default() {
            if !self.outputs(id).is_some_and(|it| it.contains_key(path)) {
                self.lost.insert(waiter);
                continue;
            }
            if let Some(it) = self.progress.get_mut(waiter.0) {
                it.remaining = it.remaining.saturating_sub(1);
            }
            if self.has_inputs(waiter) {
                self.resolve(waiter);
            }
        }
    }

    /// Makes the key of a step whose inputs are all there, once.
    fn resolve(&mut self, id: StepId) {
        let Some(step) = self.plan.step(id) else {
            return;
        };
        let digest = |(path, from): (&String, &From)| {
            let digest = match from {
                From::File(digest) => *digest,
                From::Step(id) => *self.outputs(*id)?.get(path)?,
            };
            Some((path.clone(), digest))
        };
        let Some(inputs) = step.inputs.iter().map(digest).collect() else {
            return;
        };
        let resolved = resolve(&self.toolchain, step, inputs);
        if let Some(it) = self.progress.get_mut(id.0) {
            it.resolved = Some(resolved);
        }
        self.enqueue(id);
    }

    /// Puts a step with all inputs where its next turn comes from.
    fn enqueue(&mut self, id: StepId) {
        let Some(step) = self.plan.step(id) else {
            return;
        };
        let is_missed = self.progress.get(id.0).is_some_and(|it| it.is_missed);
        if self.policy != Policy::Afresh && self.is_reusable(id) && !is_missed {
            self.unseen.insert(id);
        } else if self.policy == Policy::OnlyLook {
            self.lost.insert(id);
        } else {
            self.ready.insert((step.kind, id));
        }
    }
}
