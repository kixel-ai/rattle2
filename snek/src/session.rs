//! Runs a plan without running anything: says which step to look up or run next, and takes how that went.

use crate::Digest;
use crate::plan::{From, Plan, Step, StepId};
use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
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
    /// What starts a step and brings back its outputs, with the tools that it sees.
    pub sandbox: Digest,
}

impl Toolchain {
    /// What it is for this step.
    pub fn digest(&self, step: &Step) -> Digest {
        let checkout = if step.has_checkout {
            self.checkout.as_str()
        } else {
            ""
        };
        Digest::of_parts([
            b"snek 1".as_slice(),
            self.compiler.as_bytes(),
            self.stdlib.as_bytes(),
            checkout.as_bytes(),
            self.sandbox.as_bytes(),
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
    resolved: Option<Resolved>,
    /// Its entry was looked up, and wasn't there.
    is_missed: bool,
    damage: Option<String>,
}

/// A plan on its way.
#[derive(Debug)]
pub struct Session<'a> {
    plan: &'a Plan,
    toolchain: Toolchain,
    policy: Policy,
    /// How many steps may run at once.
    jobs: usize,
    running: usize,
    progress: Vec<Progress>,
}

impl<'a> Session<'a> {
    /// Starts a plan.
    pub fn new(plan: &'a Plan, toolchain: Toolchain, policy: Policy, jobs: usize) -> Self {
        let waiting = |_| Progress {
            state: State::Waiting,
            resolved: None,
            is_missed: false,
            damage: None,
        };
        Session {
            plan,
            toolchain,
            policy,
            jobs,
            running: 0,
            progress: plan.steps().map(waiting).collect(),
        }
    }

    /// What can start now, or nothing until something ends. If nothing is on its way either, the plan is over.
    #[expect(
        clippy::should_implement_trait,
        reason = "it may give more after it gave nothing"
    )]
    pub fn next(&mut self) -> Option<Order> {
        let mut best: Option<(StepId, Resolved)> = None;
        for (id, step) in self.plan.steps() {
            if *self.state(id) != State::Waiting {
                continue;
            }
            let Some(inputs) = self.inputs(step) else {
                self.set(id, State::Blocked);
                continue;
            };
            // Its inputs aren't all there yet.
            let Some(inputs) = inputs else { continue };
            let resolved = resolve(&self.toolchain, step, inputs);
            let is_missed = self.progress.get(id.0).is_some_and(|it| it.is_missed);
            if let Some(it) = self.progress.get_mut(id.0) {
                it.resolved = Some(resolved.clone());
            }
            if self.policy != Policy::Afresh && step.kind.is_reusable() && !is_missed {
                self.set(id, State::Busy);
                return Some(Order::Look(id, resolved));
            }
            if self.policy == Policy::OnlyLook {
                self.set(id, State::Missing);
                continue;
            }
            // The kinds are in the order in which others wait for them.
            let kind = |it: StepId| self.plan.step(it).map(|it| it.kind);
            if best.as_ref().is_none_or(|it| kind(id) < kind(it.0)) {
                best = Some((id, resolved));
            }
        }
        let (id, resolved) = best.filter(|_| self.running < self.jobs)?;
        self.running = self.running.saturating_add(1);
        self.set(id, State::Busy);
        Some(Order::Run(id, resolved))
    }

    /// Takes what the cache has for a step.
    pub fn found(&mut self, id: StepId, found: Found) {
        let state = match found {
            Found::Whole(outputs) if self.has_all(id, &outputs) => State::Reused(outputs),
            Found::Whole(_) => return self.miss(id, Some("it lacks an output".to_owned())),
            Found::Nothing => return self.miss(id, None),
            Found::Damaged(why) => return self.miss(id, Some(why)),
        };
        self.set(id, state);
    }

    /// Takes how a step ended.
    pub fn ended(&mut self, id: StepId, ended: Ended) {
        self.running = self.running.saturating_sub(1);
        let state = match ended {
            Ended::Passed(outputs) if self.has_all(id, &outputs) => State::Passed(outputs),
            Ended::Passed(_) => State::Broken("it lacks an output".to_owned()),
            Ended::Refused => State::Refused,
            Ended::Broken(why) => State::Broken(why),
        };
        self.set(id, state);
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
    }

    fn has_all(&self, id: StepId, outputs: &Outputs) -> bool {
        let step = self.plan.step(id);
        step.is_some_and(|it| {
            it.outputs.len() == outputs.len()
                && it.outputs.iter().all(|path| outputs.contains_key(path))
        })
    }

    /// None if one can't come any more, and none inside if one hasn't yet.
    fn inputs(&self, step: &Step) -> Option<Option<Outputs>> {
        let (mut inputs, mut is_whole) = (Outputs::new(), true);
        for (path, from) in &step.inputs {
            let digest = match from {
                From::File(digest) => Some(*digest),
                From::Step(id) => match self.state(*id) {
                    State::Reused(outputs) | State::Passed(outputs) => Some(*outputs.get(path)?),
                    State::Waiting | State::Busy => None,
                    _ => return None,
                },
            };
            match digest {
                Some(digest) => {
                    inputs.insert(path.to_string(), digest);
                }
                None => is_whole = false,
            }
        }
        Some(is_whole.then_some(inputs))
    }
}
