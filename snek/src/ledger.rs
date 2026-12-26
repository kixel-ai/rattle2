//! What a session shows of each crate. Only this module can say `proven`.

use crate::Digest;
use crate::explain::{Record, Was};
use crate::plan::{Aim, Claim, Kind, RATTLE, Step, StepId};
use crate::session::{Session, State};
use alloc::borrow::ToOwned;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::str::FromStr;
use serde::Serialize;

#[cfg(test)]
mod test;

/// What a crate is proven, tested or tried as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[non_exhaustive]
pub enum Target {
    /// Rattle's MIR, which is all that Rattle's proof covers.
    #[serde(rename = "mir")]
    Mir,
    /// Rattle's own binary, whose `#[test]` functions run.
    #[serde(rename = "x86_64-linux")]
    Linux,
    /// A trial, which shows nothing for sure.
    #[serde(rename = "trial")]
    Trial,
}

impl Target {
    /// All that there are.
    pub const ALL: [Target; 3] = [Target::Mir, Target::Linux, Target::Trial];

    /// Its name.
    pub fn as_str(self) -> &'static str {
        match self {
            Target::Mir => "mir",
            Target::Linux => "x86_64-linux",
            Target::Trial => "trial",
        }
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

/// No target has this name.
#[derive(Debug, PartialEq, Eq)]
pub struct UnknownTarget(String);

impl fmt::Display for UnknownTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` is no target; there are mir, x86_64-linux and trial",
            self.0
        )
    }
}

impl core::error::Error for UnknownTarget {}

impl FromStr for Target {
    type Err = UnknownTarget;

    fn from_str(text: &str) -> Result<Self, UnknownTarget> {
        let found = Target::ALL.into_iter().find(|it| it.as_str() == text);
        found.ok_or_else(|| UnknownTarget(text.to_owned()))
    }
}

/// Rattle's proof of a crate's MIR, and of all below it, that finished. Nothing outside of this module can make one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Proven {
    /// The hash of a program's MIR, which the verdict covers.
    #[serde(skip_serializing_if = "Option::is_none")]
    mir: Option<Digest>,
}

impl Proven {
    /// The hash of a program's MIR.
    pub fn mir(&self) -> Option<Digest> {
        self.mir
    }
}

/// Rattle's proof of a crate's MIR that takes contracts of foreign functions as given. One that is false voids all of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Conditional {
    /// The crates that declare those functions.
    foreign: Vec<String>,
    /// The names of the contracts that a program's verdict took, once [`Standing::named`] has its list.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    axioms: Vec<String>,
    /// The hash of that list.
    #[serde(skip_serializing_if = "Option::is_none")]
    list: Option<Digest>,
}

impl Conditional {
    /// The crates whose foreign functions it relies on.
    pub fn foreign(&self) -> &[String] {
        &self.foreign
    }

    /// The names of a program's axioms.
    pub fn axioms(&self) -> &[String] {
        &self.axioms
    }

    /// The hash of the list of them that a program's verdict wrote, or of the one that says why C keeps them. A library has none.
    pub fn list(&self) -> Option<Digest> {
        self.list
    }
}

/// This isn't the list of axioms that a verdict wrote.
#[derive(Debug, PartialEq, Eq)]
pub struct NotItsList;

impl fmt::Display for NotItsList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("this names no axiom, or isn't the list that the verdict wrote")
    }
}

impl core::error::Error for NotItsList {}

/// The names in a verdict's list of axioms, each of whose lines ends with just a newline.
fn names_in(list: &str) -> Vec<String> {
    let lines = list.split('\n').filter_map(|it| it.strip_prefix("axiom "));
    lines
        .map(|it| it.split_once(", of the symbol ").map_or(it, |it| it.0))
        .map(ToOwned::to_owned)
        .collect()
}

/// Rattle's own binary passed the crate's tests. It proves nothing about what another compiler makes of its MIR.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Tested {
    report: Digest,
}

impl Tested {
    /// The hash of the tests' own report.
    pub fn report(&self) -> Digest {
        self.report
    }
}

/// A trial that found nothing. It proves nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Trial {
    /// It was only about the functions whose names start with one of these, and not about what those call.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    only: Vec<String>,
}

impl Trial {
    /// The prefixes of the functions that it was about, or none if it was about all.
    pub fn only(&self) -> &[String] {
        &self.only
    }
}

/// Something that held for other inputs than those that are there now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Stale {
    /// What it was.
    was: Was,
    /// The first step that would have to run again.
    step: String,
    /// The inputs of it that changed.
    changed: Vec<String>,
}

impl Stale {
    /// What it was.
    pub fn was(&self) -> Was {
        self.was
    }

    /// The first step that would have to run again.
    pub fn step(&self) -> &str {
        &self.step
    }

    /// The inputs of it that changed.
    pub fn changed(&self) -> &[String] {
        &self.changed
    }
}

/// What is known of a crate for one target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
#[non_exhaustive]
pub enum Standing {
    /// Rattle proves its MIR.
    Proven(Proven),
    /// Rattle proves its MIR if what it assumes of foreign code holds, which is never the same as `Proven`.
    Conditional(Conditional),
    /// Its tests pass on this target.
    Tested(Tested),
    /// A trial found nothing.
    Trial(Trial),
    /// It was one of these, for other inputs.
    Stale(Stale),
    /// It was only compiled.
    Unproved,
    /// The interpreter's answers are there.
    Answered,
    /// These steps failed.
    Failed {
        /// Their names. If it is empty, the crate waits for one below it.
        steps: Vec<String>,
        /// The steps that didn't run because of others.
        blocked: Vec<String>,
    },
    /// Nothing is known.
    Unknown,
}

impl Standing {
    /// Names the axioms that a program's proof rests on, from the list that its verdict wrote.
    pub fn named(self, list: &str) -> Result<Self, NotItsList> {
        let Standing::Conditional(it) = self else {
            return Err(NotItsList);
        };
        let axioms = names_in(list);
        if it.list != Some(Digest::of(list.as_bytes())) || axioms.is_empty() {
            return Err(NotItsList);
        }
        Ok(Standing::Conditional(Conditional { axioms, ..it }))
    }

    /// The same for a program of which C gets a library that calls these functions of its own in the place of proven bodies. Its proof
    /// is about the bodies, so what it says holds there only if C keeps their contracts, which this list has.
    pub fn with_imports(self, axioms: Vec<String>, list: Digest) -> Self {
        let Standing::Proven(_) = self else {
            return self;
        };
        let crates = axioms.iter().filter_map(|it| it.split_once("::"));
        let crates: BTreeSet<_> = crates.map(|it| it.0.to_owned()).collect();
        Standing::Conditional(Conditional {
            foreign: crates.into_iter().collect(),
            axioms,
            list: Some(list),
        })
    }

    /// Whether what was asked for holds.
    pub fn is_good(&self) -> bool {
        matches!(
            self,
            Standing::Proven(_)
                | Standing::Conditional(_)
                | Standing::Tested(_)
                | Standing::Trial(_)
                | Standing::Unproved
                | Standing::Answered
        )
    }

    /// What a record of it says.
    pub fn was(&self) -> Option<Was> {
        match self {
            Standing::Proven(_) => Some(Was::Proven),
            Standing::Conditional(_) => Some(Was::Conditional),
            Standing::Tested(_) => Some(Was::Tested),
            Standing::Trial(_) => Some(Was::Trial),
            Standing::Failed { .. } => Some(Was::Failed),
            _ => None,
        }
    }
}

/// The target that a claim is about, if it is about any.
pub fn target_of(claim: &Claim) -> Option<Target> {
    match claim {
        Claim::Proven { .. } | Claim::Conditional { .. } => Some(Target::Mir),
        Claim::Tested { .. } => Some(Target::Linux),
        Claim::Trial { .. } => Some(Target::Trial),
        _ => None,
    }
}

/// What a session shows for one of its plan's aims, now that it is over.
pub fn settle(session: &Session<'_>, aim: &Aim) -> Standing {
    let (mut failed, mut blocked, mut is_missing) = (Vec::new(), Vec::new(), false);
    for id in &aim.needs {
        let name = session
            .plan()
            .step(*id)
            .map(|it| it.name())
            .unwrap_or_default();
        match session.state(*id) {
            State::Passed(_) | State::Reused(_) => {}
            State::Refused | State::Broken(_) => failed.push(name),
            State::Missing => is_missing = true,
            _ => blocked.push(name),
        }
    }
    if is_missing {
        return Standing::Unknown;
    }
    if !failed.is_empty() || !blocked.is_empty() || aim.needs.is_empty() {
        return Standing::Failed {
            steps: failed,
            blocked,
        };
    }
    let output = |(id, path): &(StepId, String)| session.outputs(*id)?.get(path).copied();
    // A proof only shows what its own steps wrote.
    let proven = |it: &(StepId, String)| output(it).filter(|_| aim.needs.contains(&it.0));
    let standing = match &aim.claim {
        Claim::Proven { mir } => {
            let mir = mir.as_ref().map(proven);
            (rests_on_proofs(session, aim) && mir != Some(None))
                .then(|| Standing::Proven(Proven { mir: mir.flatten() }))
        }
        Claim::Conditional { foreign, axioms } => {
            let list = axioms.as_ref().map(proven);
            (rests_on_proofs(session, aim) && list != Some(None)).then(|| {
                Standing::Conditional(Conditional {
                    foreign: foreign.clone(),
                    axioms: Vec::new(),
                    list: list.flatten(),
                })
            })
        }
        Claim::Tested { report } => {
            output(report).map(|report| Standing::Tested(Tested { report }))
        }
        Claim::Trial { only } => Some(Standing::Trial(Trial { only: only.clone() })),
        Claim::Unproved => Some(Standing::Unproved),
        Claim::Answered { .. } => Some(Standing::Answered),
    };
    // A claim that its steps can't show is a mistake in the plan, and never a proof.
    standing.unwrap_or(Standing::Failed {
        steps: Vec::new(),
        blocked: Vec::new(),
    })
}

/// The options that a step of a proof can have. A trial is the command of a proof with one more, so what a step is called
/// doesn't tell. One that the plan starts to use has to be here first, and in `rattle/snek_ledger/src/command.rt`.
const OPTIONS: [&str; 20] = [
    "--output",
    "--checked-logic",
    "--logic-hashes",
    "--logic",
    "--interface",
    "--codegen-interface",
    "--codegen-output",
    "--export-output",
    "--contracts",
    "--antt",
    "--spec",
    "--bodies",
    "--threads",
    "--crate-name",
    "--library-crates",
    "--tests",
    "--untracked",
    "--mir",
    "-O3",
    "--whole-program",
];
/// Those that it has besides if it takes contracts of foreign functions as given.
const ASSUMING: [&str; 3] = ["--image", "--foreign-stack", "--axiom"];

/// Whether this runs a step of Rattle's that proves, and is called what it runs.
fn is_proof(step: &Step, may_assume: bool) -> bool {
    let is_known = |it: &String| {
        !it.starts_with('-')
            || OPTIONS.contains(&it.as_str())
            || may_assume && ASSUMING.contains(&it.as_str())
    };
    let [rattle, first, rest @ ..] = step.command.as_slice() else {
        return false;
    };
    rattle == RATTLE && step.kind.proof() == Some(first) && rest.iter().all(is_known)
}

/// Whether the steps are only those of a proof, with the last ones of each crate, and with all that those read. One that takes
/// axioms may have those of its foreign code too.
fn rests_on_proofs(session: &Session<'_>, aim: &Aim) -> bool {
    let needs: BTreeSet<_> = aim.needs.iter().copied().collect();
    let steps: Vec<_> = needs
        .iter()
        .filter_map(|id| session.plan().step(*id))
        .collect();
    let reads = steps.iter().flat_map(|it| it.inputs.values());
    let is_closed = reads.into_iter().all(|it| match it {
        crate::plan::From::Step(id) => needs.contains(id),
        crate::plan::From::File(_) => true,
    });
    let crates: BTreeSet<_> = steps.iter().map(|it| &it.crate_name).collect();
    let has = |name: &String, kind| {
        steps
            .iter()
            .any(|it| it.crate_name == *name && it.kind == kind)
    };
    is_closed
        && steps.len() == needs.len()
        && steps.iter().all(|it| {
            let is_conditional = matches!(aim.claim, Claim::Conditional { .. });
            // What is in a folder that an earlier run left is in no key.
            it.kept.is_none()
                && (is_proof(it, is_conditional) || is_conditional && it.kind.serves_foreign())
        })
        && crates.into_iter().all(|it| {
            // Either of the last two reads the theorem.
            has(it, Kind::Bodies) && (has(it, Kind::Typing) || has(it, Kind::Verdict))
        })
}

/// What is known of an aim if nothing runs: what the cache still shows, or what the last run here showed of other inputs.
pub fn standing(session: &Session<'_>, aim: &Aim, record: Option<&Record>) -> Standing {
    let now = settle(session, aim);
    let Some(record) = record else {
        // Without a record, a crate below that isn't proven yet says nothing of this one.
        return if now.is_good() {
            now
        } else {
            Standing::Unknown
        };
    };
    if now.is_good() {
        return now;
    }
    // The first step whose inputs are known, and that has no outputs.
    let open = aim
        .needs
        .iter()
        .filter(|id| *session.state(**id) == State::Missing);
    let mut changed_at = None;
    for id in open {
        let (Some(step), Some(resolved)) = (session.plan().step(*id), session.resolved(*id)) else {
            continue;
        };
        let name = step.name();
        let before = record.steps.iter().find(|it| it.name == name);
        if let Some(before) = before.filter(|it| it.key == resolved.key) {
            match (&aim.claim, record.was) {
                (Claim::Trial { only }, Was::Trial) if step.kind == Kind::Trial => {
                    return Standing::Trial(Trial { only: only.clone() });
                }
                (_, Was::Failed) if before.has_failed => {
                    return Standing::Failed {
                        steps: [name].into(),
                        blocked: Vec::new(),
                    };
                }
                _ => {}
            }
        }
        let changes = before.map(|it| it.changes(resolved)).unwrap_or_default();
        if changed_at.is_none() {
            changed_at = Some((name, changes));
        }
    }
    match changed_at {
        Some((step, changed)) => Standing::Stale(Stale {
            was: record.was,
            step,
            changed,
        }),
        None => Standing::Unknown,
    }
}
