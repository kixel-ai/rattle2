//! What comes of each function once the solvers have answered.

use crate::module::{Outcome, Report};
use crate::smt::{self, Answer, Question};
use crate::walk::{Obligation, Place};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::num::NonZeroUsize;
use std::path::Path;

#[cfg(test)]
mod test;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// Every goal is proved.
    Validated,
    /// Nothing that was validated ever calls or names it.
    Unreached,
    /// Something in it has no rule here.
    Refused,
    /// No solver answered in time.
    Timeout,
    /// LLVM's function differs, or says more than MIR does.
    Failed,
}

#[derive(Clone, Debug)]
pub struct Verdict {
    pub kind: Kind,
    /// LLVM's name.
    pub name: String,
    /// What it is in MIR.
    pub path: String,
    /// All that keeps it from being validated, in the order of the walk, and what stopped that last. Empty if it is fine or unreached.
    pub findings: Vec<Finding>,
}

/// A goal that isn't proved, or what stopped the walk.
#[derive(Clone, Debug)]
pub struct Finding {
    pub kind: Kind,
    /// With a counterexample, it has a number for each unknown.
    pub why: String,
    /// `None` outside of a function's code.
    pub place: Option<Place>,
    /// What the solvers were asked, unless the walk stopped here.
    pub goal: Option<Goal>,
}

/// A question that a solver can answer by itself again.
#[derive(Clone, Debug)]
pub struct Goal {
    /// Goals with one text have one number.
    pub number: usize,
    pub script: String,
    /// What each of its unknowns `x0`, `x1` and so on is.
    pub names: Vec<String>,
}

impl Goal {
    /// The name of its file in the folder of [`dump`].
    pub fn file(&self) -> String {
        format!("goal-{}.smt2", self.number)
    }
}

/// What the solvers had to do.
#[derive(Clone, Copy, Debug, Default)]
pub struct Work {
    /// The goals that the walk left.
    pub goals: usize,
    /// Those with different texts.
    pub questions: usize,
}

/// Has the solvers settle all that these reports leave open. Each goal has this long.
pub fn settle(
    all: &[Vec<Report>],
    seconds: u64,
    jobs: Option<NonZeroUsize>,
) -> Result<(Vec<Vec<Verdict>>, Work), String> {
    let mut places: HashMap<&str, usize> = HashMap::new();
    let mut questions: Vec<Question> = Vec::new();
    let mut work = Work::default();
    for it in all.iter().flatten().flat_map(|it| &it.obligations) {
        work.goals += 1;
        places.entry(&it.question.text).or_insert_with(|| {
            questions.push(it.question.clone());
            questions.len() - 1
        });
    }
    work.questions = questions.len();
    let answers = smt::solve(&questions, seconds, jobs)?;
    let verdict = |report: &Report| {
        let goals = report.obligations.iter().filter_map(|it| {
            let number = places[it.question.text.as_str()];
            finding(it, number, &answers[number])
        });
        let mut findings: Vec<Finding> = goals.collect();
        let (stopped, why, place) = match &report.outcome {
            Outcome::Checked => (Kind::Validated, None, &None),
            Outcome::Unreached => (Kind::Unreached, None, &None),
            Outcome::Refused(why, place) => (Kind::Refused, Some(why), place),
            Outcome::Failed(why, place) => (Kind::Failed, Some(why), place),
        };
        findings.extend(why.map(|why| Finding {
            kind: stopped,
            why: why.clone(),
            place: place.clone(),
            goal: None,
        }));
        Verdict {
            // The worst of all.
            kind: findings.iter().map(|it| it.kind).fold(stopped, Kind::max),
            name: report.name.clone(),
            path: report.path.clone(),
            findings,
        }
    };
    let verdicts = all.iter().map(|own| own.iter().map(verdict).collect());
    Ok((verdicts.collect(), work))
}

/// What a goal's answer says against its function, if anything.
fn finding(it: &Obligation, number: usize, answer: &Answer) -> Option<Finding> {
    let (kind, why) = match answer {
        Answer::Proved(_) => return None,
        Answer::Unknown => (Kind::Timeout, it.why.clone()),
        Answer::Refuted(_, model) => {
            let when = match model {
                Ok(values) if values.is_empty() => "whatever it is given".to_string(),
                Ok(values) => {
                    let names = it.names.iter().zip(values);
                    let model: Vec<String> =
                        names.map(|(name, it)| format!("{name} is {it}")).collect();
                    format!("if {}", model.join(", "))
                }
                Err(why) => format!("but {why}"),
            };
            (Kind::Failed, format!("not {}, {when}", it.why))
        }
    };
    Some(Finding {
        kind,
        why,
        place: it.place.clone(),
        goal: Some(Goal {
            number,
            script: it.question.script(kind == Kind::Failed),
            names: it.names.clone(),
        }),
    })
}

/// Writes a file for each goal that isn't proved, which `z3 FILE` or `bitwuzla --lang smt2 -m FILE` answers again, and gives how many
/// there are. Goals with one text share a file, whose first lines say what each is of.
pub fn dump(folder: &Path, all: &[Vec<Verdict>]) -> Result<usize, String> {
    let mut files: BTreeMap<String, (String, &str)> = BTreeMap::new();
    for verdict in all.iter().flatten() {
        for it in &verdict.findings {
            let Some(goal) = &it.goal else { continue };
            let (head, _) = files
                .entry(goal.file())
                .or_insert_with(|| (String::new(), &goal.script));
            let mut say = |line: &str| {
                for line in line.lines() {
                    let _ = writeln!(head, "; {line}");
                }
            };
            say(&format!("{:?}: {} {}", it.kind, verdict.name, verdict.path));
            say(&it.why);
            if let Some(place) = &it.place {
                say(&format!("at {place}"));
            }
            for (index, name) in goal.names.iter().enumerate() {
                say(&format!("x{index} is {name}"));
            }
        }
    }
    std::fs::create_dir_all(folder).map_err(|it| format!("{folder:?}: {it}"))?;
    for (name, (head, script)) in &files {
        let path = folder.join(name);
        std::fs::write(&path, format!("{head}{script}")).map_err(|it| format!("{path:?}: {it}"))?;
    }
    Ok(files.len())
}
