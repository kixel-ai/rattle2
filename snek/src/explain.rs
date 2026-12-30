//! Why a step ran, or didn't.

use crate::Digest;
use crate::plan::{Aim, Kind};
use crate::session::{Outputs, Resolved, Session, State};
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Deserializer, Serialize};

#[cfg(test)]
mod test;

/// What a crate was at the end of an earlier run. It is only a word, from which nothing can become proven again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Was {
    /// Rattle proved its MIR.
    Proven,
    /// Rattle proved its MIR, given what it assumes of foreign code.
    Conditional,
    /// Its tests passed.
    Tested,
    /// A trial found nothing.
    Trial,
    /// Something failed.
    Failed,
}

/// The last run of one crate for one target in this checkout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// What came of it.
    pub was: Was,
    /// The prefixes of the functions that a trial was about, or none for all.
    #[serde(
        default,
        deserialize_with = "prefixes",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub only: Vec<String>,
    /// Its steps, in order.
    pub steps: Vec<StepRecord>,
}

/// Reads one prefix or `null` too, which checkouts still have in older records.
fn prefixes<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Only {
        Many(Vec<String>),
        One(Option<String>),
    }
    Ok(match Only::deserialize(from)? {
        Only::Many(it) => it,
        Only::One(it) => it.into_iter().collect(),
    })
}

/// One step of that run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepRecord {
    /// What people call it.
    pub name: String,
    /// The hash of all below.
    pub key: Digest,
    /// The compiler, the standard library and the sandbox.
    pub toolchain: Digest,
    /// Its command and outputs.
    pub command: Digest,
    /// What it read.
    pub inputs: Outputs,
    /// Whether it failed.
    pub has_failed: bool,
    /// Why it ran.
    pub why: Why,
}

/// Why a step ran, or didn't.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "why", rename_all = "lowercase", deny_unknown_fields)]
#[non_exhaustive]
pub enum Why {
    /// It didn't: a run with the same inputs, here or in another checkout, had passed.
    Reused,
    /// It hadn't run here before.
    New,
    /// These of its inputs changed since the last run here.
    Changed {
        /// By their paths in the sandbox, or `the toolchain` or `the command`.
        inputs: Vec<String>,
    },
    /// Its inputs are the same, but its entry in the cache was damaged.
    Damaged {
        /// How.
        reason: String,
    },
    /// Its inputs are the same, and the cache has no entry for them: it failed, or the entry was deleted.
    Absent,
    /// Its inputs are the same, but `--no-cache` asked for it.
    Asked,
    /// A trial always runs.
    Trial,
}

impl StepRecord {
    /// What is different now.
    pub fn changes(&self, now: &Resolved) -> Vec<String> {
        let mut changes = Vec::new();
        if self.toolchain != now.toolchain {
            changes.push("the toolchain".to_owned());
        }
        if self.command != now.command {
            changes.push("the command".to_owned());
        }
        let edited = now
            .inputs
            .iter()
            .filter(|it| self.inputs.get(it.0) != Some(it.1));
        changes.extend(edited.map(|it| it.0.clone()));
        let removed = self
            .inputs
            .keys()
            .filter(|it| !now.inputs.contains_key(*it));
        changes.extend(removed.cloned());
        changes
    }
}

/// Records what a session did for an aim. Steps whose inputs never were there aren't in it.
pub fn record(
    session: &Session<'_>,
    aim: &Aim,
    was: Was,
    only: Vec<String>,
    last: Option<&Record>,
    is_afresh: bool,
) -> Record {
    let mut steps = Vec::new();
    for id in &aim.needs {
        let (Some(step), Some(now)) = (session.plan().step(*id), session.resolved(*id)) else {
            continue;
        };
        let name = step.name();
        let before = last.and_then(|it| it.steps.iter().find(|it| it.name == name));
        let state = session.state(*id);
        let changes = before.map(|it| it.changes(now));
        let why = match (state, session.damage(*id), changes) {
            (State::Reused(_), ..) => Why::Reused,
            (_, Some(reason), _) => Why::Damaged {
                reason: reason.to_owned(),
            },
            (_, _, None) if !session.is_forced(*id) => Why::New,
            (_, _, Some(inputs)) if !inputs.is_empty() => Why::Changed { inputs },
            _ if step.kind == Kind::Trial => Why::Trial,
            _ if session.is_forced(*id) => Why::Asked,
            _ if is_afresh => Why::Asked,
            _ => Why::Absent,
        };
        steps.push(StepRecord {
            name,
            key: now.key,
            toolchain: now.toolchain,
            command: now.command,
            inputs: now.inputs.clone(),
            has_failed: *state == State::Refused,
            why,
        });
    }
    Record { was, only, steps }
}
