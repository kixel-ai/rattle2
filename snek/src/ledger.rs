//! What a session shows of each crate. Only this module can say `proven`.

use crate::Digest;
use crate::explain::{Record, Was};
use crate::plan::{
    Aim, Claim, DESTROY, From as PlanFrom, HOSTED_JOINED, HOSTED_PROVEN, Kind, Plan, RATTLE, Step,
    StepId,
};
use crate::session::{Session, State};
use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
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
    /// A hosted executable lowered and linked by mir2llvm.
    #[serde(rename = "mir2llvm-hosted")]
    Hosted,
    /// A trial, which shows nothing for sure.
    #[serde(rename = "trial")]
    Trial,
}

impl Target {
    /// All that there are.
    pub const ALL: [Target; 4] = [Target::Mir, Target::Linux, Target::Hosted, Target::Trial];

    /// Its name.
    pub fn as_str(self) -> &'static str {
        match self {
            Target::Mir => "mir",
            Target::Linux => "x86_64-linux",
            Target::Hosted => "mir2llvm-hosted",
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
            "`{}` is no target; there are mir, x86_64-linux, mir2llvm-hosted and trial",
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

/// Why a claim cannot be supported by the steps that it names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum LedgerRejection {
    /// The claim names a step that was not in the plan.
    UnknownStep { id: usize },
    /// A step reads another step outside the claim.
    UnclosedInput { step: String, dependency: String },
    /// A proof command contains an option that this ledger does not recognize.
    UnknownOption { step: String, flag: String },
    /// A step doesn't run the part of Rattle's proof that it is called after.
    NotAProof { step: String, command: String },
    /// A proof step starts with files left by an earlier run.
    Kept { step: String, path: String },
    /// A crate is missing a step required by a proof.
    MissingStep {
        crate_name: String,
        kind: &'static str,
    },
    /// A claim names an output that none of its own steps wrote.
    MissingOutput { step: String, output: String },
    /// No steps can support an empty claim.
    EmptyNeeds { folder: String },
}

impl fmt::Display for LedgerRejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownStep { id } => write!(f, "the claim names unknown step {id}"),
            Self::UnclosedInput { step, dependency } => write!(
                f,
                "{step} reads step {dependency}, which is outside the claim"
            ),
            Self::UnknownOption { step, flag } => {
                write!(f, "{step} uses unknown proof option `{flag}`")
            }
            Self::NotAProof { step, command } => {
                write!(f, "{step} is no step of a proof, as it runs `{command}`")
            }
            Self::Kept { step, path } => {
                write!(f, "{step} starts from what an earlier run left in `{path}`")
            }
            Self::MissingStep { crate_name, kind } => {
                write!(f, "crate {crate_name} has no {kind} step")
            }
            Self::MissingOutput { step, output } => {
                write!(
                    f,
                    "no step of the claim wrote `{output}`, which it expects of {step}"
                )
            }
            Self::EmptyNeeds { folder } => write!(f, "claim for {folder} has no steps"),
        }
    }
}

impl core::error::Error for LedgerRejection {}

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
    /// What a claim with a [`LedgerRejection`] is worth: nothing, though none of its steps failed.
    pub fn rejected() -> Self {
        Standing::Failed {
            steps: Vec::new(),
            blocked: Vec::new(),
        }
    }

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
        Claim::Tested { hosted, .. } => Some(if *hosted {
            Target::Hosted
        } else {
            Target::Linux
        }),
        Claim::Trial { .. } => Some(Target::Trial),
        _ => None,
    }
}

/// What a session shows for one of its plan's aims, now that it is over.
pub fn settle(session: &Session<'_>, aim: &Aim) -> Result<Standing, LedgerRejection> {
    if aim.needs.is_empty() {
        return Err(LedgerRejection::EmptyNeeds {
            folder: aim.folder.clone(),
        });
    }
    let (mut failed, mut blocked, mut is_missing) = (Vec::new(), Vec::new(), false);
    for id in &aim.needs {
        let name = || session.plan().step(*id).map(Step::name).unwrap_or_default();
        match session.state(*id) {
            State::Passed(_) | State::Reused(_) => {}
            State::Refused | State::Broken(_) => failed.push(name()),
            State::Missing => is_missing = true,
            _ => blocked.push(name()),
        }
    }
    if is_missing {
        return Ok(Standing::Unknown);
    }
    if !failed.is_empty() || !blocked.is_empty() {
        return Ok(Standing::Failed {
            steps: failed,
            blocked,
        });
    }
    let output = |it: &(StepId, String)| {
        let found = session.outputs(it.0).and_then(|all| all.get(&it.1));
        found
            .copied()
            .ok_or_else(|| LedgerRejection::MissingOutput {
                step: name_of(session, it.0),
                output: it.1.clone(),
            })
    };
    // A proof only shows what its own steps wrote.
    let proven = |it: &(StepId, String)| {
        if aim.needs.contains(&it.0) {
            output(it)
        } else {
            Err(LedgerRejection::MissingOutput {
                step: name_of(session, it.0),
                output: it.1.clone(),
            })
        }
    };
    Ok(match &aim.claim {
        Claim::Proven { mir } => {
            rests_on_proofs(session, aim)?;
            let mir = mir.as_ref().map(proven).transpose()?;
            Standing::Proven(Proven { mir })
        }
        Claim::Conditional { foreign, axioms } => {
            rests_on_proofs(session, aim)?;
            if let Some((id, path)) = axioms {
                let verdict = session.plan().step(*id);
                if !verdict.is_some_and(|it| {
                    it.kind == Kind::Verdict
                        && it
                            .outputs
                            .first()
                            .is_some_and(|output| path == &format!("{output}.axioms"))
                }) {
                    return Err(LedgerRejection::MissingOutput {
                        step: name_of(session, *id),
                        output: path.clone(),
                    });
                }
            }
            Standing::Conditional(Conditional {
                foreign: foreign.clone(),
                axioms: Vec::new(),
                list: axioms.as_ref().map(proven).transpose()?,
            })
        }
        Claim::Tested { report, .. } => {
            tested_is_sound(session, aim, report)?;
            Standing::Tested(Tested {
                report: output(report)?,
            })
        }
        Claim::Trial { only } => Standing::Trial(Trial { only: only.clone() }),
        Claim::Unproved => Standing::Unproved,
        Claim::Answered { printed, ran } => {
            answered_is_sound(session, aim, printed, ran)?;
            Standing::Answered
        }
    })
}

fn name_of(session: &Session<'_>, id: StepId) -> String {
    let step = session.plan().step(id);
    step.map_or_else(|| format!("unknown step {}", id.0), Step::name)
}

/// The options that a step of a proof can have. A trial is the command of a proof with one more, so what a step is called
/// doesn't tell. One that the plan starts to use has to be here first, and in `rattle/snek_ledger/src/command.rt`.
const OPTIONS: [&str; 22] = [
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
    "--notes",
    "--no-fallback",
];
/// Those that it has besides if it takes contracts of foreign functions as given.
const ASSUMING: [&str; 3] = ["--image", "--foreign-stack", "--axiom"];

/// Refuses all but a step of Rattle's that proves, and that is called what it runs.
fn check_proof(step: &Step, may_assume: bool) -> Result<(), LedgerRejection> {
    let options = match step.command.as_slice() {
        [rattle, first, rest @ ..] if rattle == RATTLE && step.kind.proof() == Some(first) => rest,
        other => {
            return Err(LedgerRejection::NotAProof {
                step: step.name(),
                command: other.get(..2).unwrap_or(other).join(" "),
            });
        }
    };
    let is_known = |it: &String| {
        !it.starts_with('-')
            || OPTIONS.contains(&it.as_str())
            || may_assume && ASSUMING.contains(&it.as_str())
    };
    match options.iter().find(|it| !is_known(it)) {
        Some(flag) => Err(LedgerRejection::UnknownOption {
            step: step.name(),
            flag: flag.clone(),
        }),
        None => Ok(()),
    }
}

/// Whether a step runs a recognized proof command, with the options allowed for its role.
pub(crate) fn is_proof_command(step: &Step, may_assume: bool) -> bool {
    check_proof(step, may_assume).is_ok()
}

/// Refuses a claim unless its steps are only those of a proof, with the last ones of each crate, and with all that those read. One that takes
/// axioms may have those of its foreign code too.
fn rests_on_proofs(session: &Session<'_>, aim: &Aim) -> Result<(), LedgerRejection> {
    rests_on_proof_steps(
        session,
        &aim.needs,
        matches!(aim.claim, Claim::Conditional { .. }),
    )
}

fn rests_on_proof_steps(
    session: &Session<'_>,
    proof_ids: &[StepId],
    is_conditional: bool,
) -> Result<(), LedgerRejection> {
    let needs: BTreeSet<_> = proof_ids.iter().copied().collect();
    let steps: Vec<_> = needs
        .iter()
        .map(|id| {
            let step = session.plan().step(*id);
            step.ok_or(LedgerRejection::UnknownStep { id: id.0 })
        })
        .collect::<Result<_, _>>()?;
    let crates: BTreeSet<_> = steps.iter().map(|it| &it.crate_name).collect();
    let has = |name: &String, kind| {
        steps
            .iter()
            .any(|it| it.crate_name == *name && it.kind == kind)
    };
    for step in &steps {
        if let Some(path) = &step.kept {
            return Err(LedgerRejection::Kept {
                step: step.name(),
                path: path.clone(),
            });
        }
        if !(is_conditional && step.kind.serves_foreign()) {
            check_proof(step, is_conditional)?;
        }
    }
    for crate_name in crates {
        if !has(crate_name, Kind::Bodies) {
            return Err(LedgerRejection::MissingStep {
                crate_name: crate_name.clone(),
                kind: "Bodies",
            });
        }
        if !has(crate_name, Kind::Typing) && !has(crate_name, Kind::Verdict) {
            return Err(LedgerRejection::MissingStep {
                crate_name: crate_name.clone(),
                kind: "Typing or Verdict",
            });
        }
    }
    for step in &steps {
        for input in step.inputs.values() {
            if let crate::plan::From::Step(id) = input
                && !needs.contains(id)
            {
                return Err(LedgerRejection::UnclosedInput {
                    step: step.name(),
                    dependency: name_of(session, *id),
                });
            }
        }
    }
    Ok(())
}

/// The interpreter may consume only the MIR from a verdict that is itself in
/// the proof chain. This keeps a planner from wiring `print` to an unproved
/// executable or MIR package.
fn answered_is_sound(
    session: &Session<'_>,
    aim: &Aim,
    printed: &(StepId, String),
    ran: &[(StepId, String)],
) -> Result<(), LedgerRejection> {
    let print = session
        .plan()
        .step(printed.0)
        .ok_or(LedgerRejection::UnknownStep { id: printed.0.0 })?;
    if print.kind != Kind::Print || !aim.needs.contains(&printed.0) {
        return Err(LedgerRejection::NotAProof {
            step: print.name(),
            command: print.command.join(" "),
        });
    }
    let Some((mir_path, mir_id)) = print.inputs.iter().find_map(|(path, from)| {
        path.ends_with(".mir")
            .then_some((path, *from))
            .and_then(|(path, from)| match from {
                PlanFrom::Step(id) => Some((path, id)),
                PlanFrom::File(_) => None,
            })
    }) else {
        return Err(LedgerRejection::MissingStep {
            crate_name: print.crate_name.clone(),
            kind: "MIR verdict input",
        });
    };
    let verdict = session
        .plan()
        .step(mir_id)
        .ok_or(LedgerRejection::UnknownStep { id: mir_id.0 })?;
    if !aim.needs.contains(&mir_id)
        || verdict.kind != Kind::Verdict
        || !verdict.command.iter().any(|it| it == "--mir")
        || !verdict.outputs.contains(mir_path)
    {
        return Err(LedgerRejection::MissingStep {
            crate_name: print.crate_name.clone(),
            kind: "Covers-verified MIR verdict",
        });
    }
    rests_on_proof_steps(session, &proof_steps(session, aim), false)?;
    require_output(session, printed)?;
    for output in ran {
        require_output(session, output)?;
    }
    Ok(())
}

/// A test report is meaningful only when the test step ran the executable that a verdict in the same proof chain made, or that was
/// built from the MIR of one where Rattle's own backend can't run.
fn tested_is_sound(
    session: &Session<'_>,
    aim: &Aim,
    report: &(StepId, String),
) -> Result<(), LedgerRejection> {
    let step = |id: StepId| {
        session
            .plan()
            .step(id)
            .ok_or(LedgerRejection::UnknownStep { id: id.0 })
    };
    let needed = |id: StepId, kind: &'static str| {
        let step = step(id)?;
        if aim.needs.contains(&id) {
            return Ok(step);
        }
        Err(LedgerRejection::MissingStep {
            crate_name: step.crate_name.clone(),
            kind,
        })
    };
    // The step that made this input of that step, if one did.
    let maker = |of: &Step, is_it: &dyn Fn(&str) -> bool, kind| {
        let made = of.inputs.iter().find_map(|(path, from)| match from {
            PlanFrom::Step(id) if is_it(path) => Some((*id, path.clone())),
            _ => None,
        });
        made.ok_or_else(|| LedgerRejection::MissingStep {
            crate_name: of.crate_name.clone(),
            kind,
        })
    };
    let test = needed(report.0, "test harness")?;
    let executable = test.command.get(1).filter(|_| test.kind == Kind::Test);
    let Some(executable) = executable else {
        return Err(LedgerRejection::NotAProof {
            step: test.name(),
            command: test.command.join(" "),
        });
    };
    if !test.outputs.contains(&report.1) {
        return Err(LedgerRejection::MissingOutput {
            step: test.name(),
            output: report.1.clone(),
        });
    }
    let (compiled, _) = maker(test, &|it| it == executable, "test harness executable")?;
    let built = needed(compiled, "test harness executable")?;
    let (verdict, output) = if built.kind == Kind::Build {
        let is_proven = |it: &str| it.ends_with(HOSTED_PROVEN);
        let (printed, _) = maker(built, &is_proven, "proven MIR of the test harness")?;
        let printed = needed(printed, "proven MIR of the test harness")?;
        maker(printed, &|it| it.ends_with(".mir"), "MIR verdict input")?
    } else {
        (compiled, executable.clone())
    };
    let kind = "Covers-verified test harness verdict";
    let verdict = needed(verdict, kind)?;
    if verdict.kind != Kind::Verdict || !verdict.outputs.contains(&output) {
        return Err(LedgerRejection::MissingStep {
            crate_name: test.crate_name.clone(),
            kind,
        });
    }
    runs_the_library(session, aim, test, verdict, executable)?;
    if built.kind == Kind::Build {
        compiles_the_proof(session, built, verdict, &output, executable)?;
    }
    rests_on_proof_steps(session, &proof_steps(session, aim), false)?;
    require_output(session, report)?;
    Ok(())
}

/// Refuses a test whose program was proved without the library that it is about, or that runs another list than that library's. It
/// follows the files from the harness's verdict back to the library's first step, each to the step that wrote it.
fn runs_the_library(
    session: &Session<'_>,
    aim: &Aim,
    test: &Step,
    verdict: &Step,
    harness: &str,
) -> Result<(), LedgerRejection> {
    let missing = |of: &Step, kind| LedgerRejection::MissingStep {
        crate_name: of.crate_name.clone(),
        kind,
    };
    // The step of this kind that wrote what that one reads at this path.
    let maker = |of: &Step, path: String, kind: Kind, what| {
        let Some(PlanFrom::Step(id)) = of.inputs.get(&path) else {
            return Err(missing(of, what));
        };
        let made = session.plan().step(*id);
        let made = made.ok_or(LedgerRejection::UnknownStep { id: id.0 })?;
        let is_it = made.kind == kind && made.outputs.contains(&path) && aim.needs.contains(id);
        is_it
            .then_some((*id, made))
            .ok_or_else(|| missing(of, what))
    };
    let what = "list of the tests of the library";
    let list = test.command.get(2).ok_or_else(|| missing(test, what))?;
    let stem = list
        .strip_suffix(".test-list")
        .filter(|it| it.ends_with("-tests"))
        .ok_or_else(|| missing(test, what))?;
    let (listing, _) = maker(test, list.clone(), Kind::TestList, what)?;

    let what = "proof of the library in the test harness";
    let (_, bodies) = maker(verdict, format!("{harness}.rtb"), Kind::Bodies, what)?;
    let (_, theorem) = maker(verdict, format!("{harness}.theorem"), Kind::Theorem, what)?;
    let (_, compiled) = maker(verdict, format!("{stem}.rtb"), Kind::Bodies, what)?;
    let (_, typing) = maker(verdict, format!("{stem}.typing"), Kind::Typing, what)?;
    let (_, proved) = maker(typing, format!("{stem}.theorem"), Kind::Theorem, what)?;
    let (stated, contracts) = maker(proved, format!("{stem}.contracts"), Kind::Contracts, what)?;
    let (interface, read) = maker(bodies, format!("{stem}.rti"), Kind::Interface, what)?;
    // No other step of the claim may be the harness's interface, which nothing reads.
    let front = aim.needs.iter().filter_map(|id| session.plan().step(*id));
    let fronts: Vec<_> = front
        .filter(|it| it.outputs.contains(&format!("{harness}.rti")))
        .collect();
    let [front] = fronts.as_slice() else {
        return Err(missing(verdict, what));
    };
    if front.kind != Kind::Interface {
        return Err(missing(front, what));
    }
    for step in [*front, bodies, theorem] {
        for end in ["rti", "rtc"] {
            let (id, _) = maker(step, format!("{stem}.{end}"), Kind::Interface, what)?;
            if id != interface {
                return Err(missing(step, what));
            }
        }
    }
    for end in ["contracts", "contracts.below"] {
        let (id, _) = maker(theorem, format!("{stem}.{end}"), Kind::Contracts, what)?;
        if id != stated {
            return Err(missing(theorem, what));
        }
    }
    // What lists the tests is told of the library just what its interface is, but for the layouts that only that writes.
    let mut command = vec![RATTLE.to_owned(), "test-list".to_owned()];
    let mut words = read.command.iter().skip(2);
    while let Some(word) = words.next() {
        match word.as_str() {
            "--codegen-output" => drop(words.next()),
            "--output" => {
                words.next();
                command.extend([word.clone(), list.clone()]);
            }
            _ => command.push(word.clone()),
        }
    }
    is_just(session, listing, &command, &read.inputs, list)?;
    // Each step of the library reads the same source.
    let source = |of: &Step| -> Vec<_> {
        let inputs = of.inputs.iter();
        let inputs = inputs.filter(|(path, _)| {
            let mut parts = path.splitn(4, '/').skip(2);
            path.starts_with("crates/") && parts.next() == Some("src")
        });
        inputs.map(|(path, from)| (path.clone(), *from)).collect()
    };
    let wanted = source(read);
    for step in [compiled, contracts, proved] {
        if wanted.is_empty() || source(step) != wanted {
            return Err(missing(step, "source of the library"));
        }
    }
    Ok(())
}

/// Refuses a step that does anything but this.
fn is_just(
    session: &Session<'_>,
    id: StepId,
    command: &[String],
    inputs: &BTreeMap<String, PlanFrom>,
    output: &str,
) -> Result<(), LedgerRejection> {
    let step = session.plan().step(id);
    let step = step.ok_or(LedgerRejection::UnknownStep { id: id.0 })?;
    let is_it = step.command == command
        && step.inputs == *inputs
        && step.outputs == [output]
        && !step.has_checkout
        && step.kept.is_none();
    is_it
        .then_some(())
        .ok_or_else(|| LedgerRejection::NotAProof {
            step: step.name(),
            command: step.command.join(" "),
        })
}

/// Refuses a hosted build of anything but the bodies that this verdict is about. It compares its package's `main` with that of the
/// verdict, so each of the steps between has to be the one that makes just that. What the programs that join and print do is only tested.
fn compiles_the_proof(
    session: &Session<'_>,
    built: &Step,
    verdict: &Step,
    mir: &str,
    harness: &str,
) -> Result<(), LedgerRejection> {
    let missing = |of: &Step| LedgerRejection::MissingStep {
        crate_name: of.crate_name.clone(),
        kind: "build of the proven test harness",
    };
    let maker = |of: &Step, path: &str| match of.inputs.get(path) {
        Some(PlanFrom::Step(id)) => match session.plan().step(*id) {
            Some(step) => Ok((*id, step)),
            None => Err(LedgerRejection::UnknownStep { id: id.0 }),
        },
        _ => Err(missing(of)),
    };
    let name = harness
        .strip_prefix("proofs/")
        .ok_or_else(|| missing(built))?;
    let entry = format!("{name}::main");
    let (packed, joined) = (
        format!("{harness}.hosted.json"),
        format!("{harness}{HOSTED_JOINED}"),
    );
    let (proven, whole) = (
        format!("{harness}{HOSTED_PROVEN}"),
        format!("{harness}.whole"),
    );
    let ids = [
        maker(built, &packed)?,
        maker(built, &joined)?,
        maker(built, &proven)?,
    ];
    let [(packing, _), (joining, both), (proving, printed)] = ids;
    let tool = PlanFrom::Step(maker(printed, MIRTEXT)?.0);
    let (linked, bodies) = maker(both, &whole)?;

    let inputs = [(&packed, packing), (&joined, joining), (&proven, proving)];
    let inputs = inputs.map(|(path, id)| (path.clone(), PlanFrom::Step(id)));
    let is_build = built.command == Plan::new().hosted_build_command(&entry, None, false, false)
        && built.inputs == inputs.into()
        && built.outputs == [harness]
        && !built.has_checkout;
    if !is_build {
        return Err(missing(built));
    }
    let prints = [
        (
            packing,
            whole.as_str(),
            PlanFrom::Step(linked),
            Some(DESTROY),
            &packed,
        ),
        (
            joining,
            whole.as_str(),
            PlanFrom::Step(linked),
            None,
            &joined,
        ),
        (
            proving,
            mir,
            *printed.inputs.get(mir).ok_or_else(|| missing(printed))?,
            None,
            &proven,
        ),
    ];
    for (id, of, from, more, output) in prints {
        let command = ["hosted-mirtext", "program", of, &entry]
            .into_iter()
            .chain(more);
        let command: Vec<_> = command.map(str::to_owned).collect();
        let inputs = [(of.to_owned(), from), (MIRTEXT.to_owned(), tool)].into();
        is_just(session, id, &command, &inputs, output)?;
    }
    // All that the verdict has bodies of, in its order.
    let after = verdict.command.iter().skip(1);
    let named = verdict.command.iter().zip(after);
    let named = named.filter(|it| it.0 == "--bodies");
    let command = ["hosted-join", name].map(str::to_owned).into_iter();
    let command: Vec<_> = command.chain(named.map(|it| it.1.clone())).collect();
    let inputs = verdict.inputs.iter().filter(|it| it.0.ends_with(".rtb"));
    let mut inputs: BTreeMap<_, _> = inputs.map(|(path, from)| (path.clone(), *from)).collect();
    inputs.insert(JOIN.to_owned(), PlanFrom::Step(maker(bodies, JOIN)?.0));
    is_just(session, linked, &command, &inputs, &whole)
}

/// The programs that print MIR and that join bodies.
const MIRTEXT: &str = "proofs/mirtext";
const JOIN: &str = "proofs/join";

/// Those that a claim needs and that prove something.
fn proof_steps(session: &Session<'_>, aim: &Aim) -> Vec<StepId> {
    let proves = |id: &StepId| {
        let step = session.plan().step(*id);
        step.is_some_and(|it| it.kind.proof().is_some())
    };
    aim.needs.iter().copied().filter(proves).collect()
}

fn require_output(
    session: &Session<'_>,
    place: &(StepId, String),
) -> Result<Digest, LedgerRejection> {
    session
        .outputs(place.0)
        .and_then(|all| all.get(&place.1))
        .copied()
        .ok_or_else(|| LedgerRejection::MissingOutput {
            step: name_of(session, place.0),
            output: place.1.clone(),
        })
}

/// What is known of an aim if nothing runs: what the cache still shows, or what the last run here showed of other inputs.
pub fn standing(
    session: &Session<'_>,
    aim: &Aim,
    record: Option<&Record>,
) -> Result<Standing, LedgerRejection> {
    let now = settle(session, aim)?;
    let Some(record) = record else {
        // Without a record, a crate below that isn't proven yet says nothing of this one.
        return if now.is_good() {
            Ok(now)
        } else {
            Ok(Standing::Unknown)
        };
    };
    if now.is_good() {
        return Ok(now);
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
                    return Ok(Standing::Trial(Trial { only: only.clone() }));
                }
                (_, Was::Failed) if before.has_failed => {
                    return Ok(Standing::Failed {
                        steps: [name].into(),
                        blocked: Vec::new(),
                    });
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
        Some((step, changed)) => Ok(Standing::Stale(Stale {
            was: record.was,
            step,
            changed,
        })),
        None => Ok(Standing::Unknown),
    }
}
