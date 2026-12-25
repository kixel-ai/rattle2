//! What comes of each function once the solvers have answered.

use crate::module::{Outcome, Report};
use crate::smt::{self, Answer, Question};
use std::collections::HashMap;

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
    /// Empty if it is fine. With a counterexample, it has a number for each unknown.
    pub why: String,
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
pub fn settle(all: &[Vec<Report>], seconds: u64) -> Result<(Vec<Vec<Verdict>>, Work), String> {
    let mut places: HashMap<&str, usize> = HashMap::new();
    let mut questions: Vec<Question> = Vec::new();
    let mut work = Work::default();
    for report in all.iter().flatten() {
        let Outcome::Checked(goals) = &report.outcome else {
            continue;
        };
        for it in goals {
            work.goals += 1;
            places.entry(&it.question.text).or_insert_with(|| {
                questions.push(it.question.clone());
                questions.len() - 1
            });
        }
    }
    work.questions = questions.len();
    let answers = smt::solve(&questions, seconds)?;
    let verdict = |report: &Report| {
        let (kind, why) = match &report.outcome {
            Outcome::Unreached => (Kind::Unreached, String::new()),
            Outcome::Refused(why) => (Kind::Refused, why.clone()),
            Outcome::Failed(why) => (Kind::Failed, why.clone()),
            Outcome::Checked(goals) => {
                let goals = goals.iter();
                let mut worst = (Kind::Validated, String::new());
                for (it, answer) in
                    goals.map(|it| (it, &answers[places[it.question.text.as_str()]]))
                {
                    let next = match answer {
                        Answer::Proved(_) => continue,
                        Answer::Unknown => (Kind::Timeout, it.why.clone()),
                        Answer::Refuted(_, values) => {
                            let names = it.names.iter().zip(values);
                            let model: Vec<String> =
                                names.map(|(name, it)| format!("{name} is {it}")).collect();
                            let when = match model.is_empty() {
                                true => "whatever it is given".to_string(),
                                false => format!("if {}", model.join(", ")),
                            };
                            (Kind::Failed, format!("not {}, {when}", it.why))
                        }
                    };
                    if next.0 > worst.0 {
                        worst = next;
                    }
                }
                worst
            }
        };
        Verdict {
            kind,
            name: report.name.clone(),
            path: report.path.clone(),
            why,
        }
    };
    let verdicts = all.iter().map(|own| own.iter().map(verdict).collect());
    Ok((verdicts.collect(), work))
}
