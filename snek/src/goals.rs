//! What Rattle and AnTT print of a crate that they refuse, as records.
//!
//! Every line goes to one record, or to [`Report::unparsed`]. So nothing that they say is lost.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

#[cfg(test)]
mod test;

/// How many errors Rattle prints of more.
const MOST_PRINTED: usize = 100;

/// All that a step printed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Report {
    /// What is wrong.
    pub problems: Vec<Problem>,
    /// How many more there are, which Rattle didn't print.
    pub omitted: usize,
    /// What isn't in a form that we know, as it is.
    pub unparsed: Vec<String>,
}

/// Where something is, with its line and column from 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Place {
    /// As Rattle names it, which is in the sandbox.
    pub file: String,
    /// The line.
    pub line: usize,
    /// The column.
    pub column: usize,
}

/// One error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    /// Its first line.
    pub message: String,
    /// Where it is, if it is in a file.
    #[serde(flatten)]
    pub place: Option<Place>,
    /// The function whose goals are open.
    #[serde(rename = "fn", skip_serializing_if = "Option::is_none")]
    pub function: Option<String>,
    /// Those goals.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub goals: Vec<Goal>,
    /// The rest: what the message goes on with, and how to answer the goals.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub details: Vec<String>,
    /// All of it, as it was printed.
    pub text: String,
}

/// Something that isn't proven.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Goal {
    /// The file with its function.
    pub file: Option<String>,
    /// Its function.
    #[serde(rename = "fn")]
    pub function: Option<String>,
    /// Its name.
    pub goal: String,
    /// The line that it comes from, if it comes from one.
    pub line: Option<usize>,
    /// What isn't proven.
    pub claim: String,
    /// What a proof may use, each with its type.
    pub hypotheses: Vec<Hypothesis>,
    /// What Rattle says of it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hints: Vec<String>,
}

/// A fact that is known where the goal is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hypothesis {
    /// Its name.
    pub name: String,
    /// Its type, which has a line for each way that led there.
    #[serde(rename = "type")]
    pub claim: String,
}

/// Reads what a step printed.
pub fn parse(printed: &str) -> Report {
    let mut report = Report::default();
    let mut lines = printed.lines().peekable();
    while let Some(line) = lines.next() {
        if line.is_empty() {
            continue;
        }
        if let Some(count) = count_of(line) {
            // It is right about how many come before it, or we misread one.
            let printed = count.min(MOST_PRINTED);
            report.omitted = count.saturating_sub(MOST_PRINTED);
            if printed != report.problems.len() {
                report.unparsed.push(line.to_owned());
            }
            continue;
        }
        let Some(message) = line.strip_prefix("error: ") else {
            report.unparsed.push(line.to_owned());
            continue;
        };
        let mut block = Vec::new();
        while let Some(line) = lines
            .next_if(|it| !it.is_empty() && !it.starts_with("error: ") && count_of(it).is_none())
        {
            block.push(line);
        }
        let (problem, unparsed) = problem(line, message, &block);
        report.problems.push(problem);
        report.unparsed.extend(unparsed);
    }
    report
}

/// What the runner of a crate's tests printed when one failed, which has no goals.
pub fn of_tests(printed: &str) -> Report {
    let problem = Problem {
        message: "the tests failed".to_owned(),
        place: None,
        function: None,
        goals: Vec::new(),
        details: printed.lines().map(ToOwned::to_owned).collect(),
        text: printed.to_owned(),
    };
    Report {
        problems: [problem].into(),
        ..Report::default()
    }
}

/// The line that ends a report.
fn count_of(line: &str) -> Option<usize> {
    let count = line.strip_prefix("found ")?;
    let count = count
        .strip_suffix(" errors")
        .or(count.strip_suffix(" error"))?;
    count.parse().ok()
}

fn place(text: &str) -> Option<Place> {
    let mut parts = text.rsplitn(3, ':');
    let (column, line) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    let file = parts.next()?.to_owned();
    Some(Place { file, line, column })
}

/// A line of the source that a problem shows, with a bar after its number or after nothing.
fn is_excerpt(line: &str) -> bool {
    let Some((margin, _)) = line.split_once('|') else {
        return false;
    };
    margin.ends_with(' ')
        && margin.trim().bytes().all(|it| it.is_ascii_digit())
        && !line.starts_with("     ")
        || margin.trim().is_empty() && line.trim_start_matches([' ', '|', '^']).is_empty()
}

fn problem(first: &str, message: &str, block: &[&str]) -> (Problem, Vec<String>) {
    let mut text = first.to_owned();
    for line in block {
        text.push('\n');
        text.push_str(line);
    }
    let mut problem = Problem {
        message: message.to_owned(),
        place: None,
        function: None,
        goals: Vec::new(),
        details: Vec::new(),
        text,
    };

    // First the place and its line of source, and then what the message goes on with.
    let mut rest = block;
    if let [arrow, below @ ..] = rest
        && let Some(found) = arrow.trim_start().strip_prefix("--> ")
    {
        problem.place = place(found);
        if problem.place.is_none() {
            return (problem, block.iter().map(|it| (*it).to_owned()).collect());
        }
        let shown = below.iter().take(3).take_while(|it| is_excerpt(it)).count();
        rest = below.get(shown..).unwrap_or_default();
    }
    let has_goals = message.contains(" has goals that ")
        || message == "these invariants of its values aren't proved";
    if !has_goals {
        let lines = rest
            .iter()
            .map(|it| it.strip_prefix("    ").unwrap_or(it).to_owned());
        problem.details = lines.collect();
        return (problem, Vec::new());
    }

    problem.function = message
        .strip_prefix('`')
        .and_then(|it| it.split_once('`'))
        .map(|it| it.0.to_owned());
    let mut reader = Reader {
        file: problem.place.as_ref().map(|it| it.file.clone()),
        function: problem.function.clone(),
        ..Reader::default()
    };
    for line in rest {
        reader.take(line);
    }
    reader.unparsed.append(&mut reader.unused);
    if reader.goals.is_empty() {
        reader
            .unparsed
            .push("a function has goals, and none is above".to_owned());
    }
    (problem.goals, problem.details) = (reader.goals, reader.details);
    (problem, reader.unparsed)
}

/// What the lines below a function are about.
#[derive(Default, PartialEq)]
enum Part {
    /// What is known, and the goals.
    #[default]
    Facts,
    /// The contract of a closure of it.
    Contract,
    /// How to answer the goals.
    Advice,
}

/// What a line that is further in belongs to.
#[derive(Default)]
enum Last {
    #[default]
    Nothing,
    Fact,
    Goal,
}

#[derive(Default)]
struct Reader {
    file: Option<String>,
    function: Option<String>,
    part: Part,
    last: Last,
    known: Vec<Hypothesis>,
    /// The facts since the last goal, which mean that there is another.
    unused: Vec<String>,
    goals: Vec<Goal>,
    details: Vec<String>,
    unparsed: Vec<String>,
}

/// `NAME : TYPE`, where a name has no space.
fn fact(line: &str) -> Option<Hypothesis> {
    let (name, claim) = line
        .split_once(" : ")
        .or_else(|| Some((line.strip_suffix(" :")?, "")))?;
    (!name.is_empty() && !name.contains(' ')).then(|| Hypothesis {
        name: name.to_owned(),
        claim: claim.to_owned(),
    })
}

impl Reader {
    fn take(&mut self, whole: &str) {
        let Some(line) = whole.strip_prefix("    ") else {
            self.unparsed.push(whole.to_owned());
            return;
        };
        match self.part {
            Part::Advice => {
                // Only goals that we misread could be here.
                let is_goal = line.starts_with("goal ") || line.starts_with("by hand ");
                let to = if is_goal {
                    &mut self.unparsed
                } else {
                    &mut self.details
                };
                to.push(line.to_owned());
            }
            Part::Contract => {
                if line.starts_with("-- the goals of ") {
                    self.part = Part::Facts;
                }
                self.details.push(line.to_owned());
            }
            Part::Facts => self.take_fact(line),
        }
    }

    fn take_fact(&mut self, line: &str) {
        if line.starts_with("-- the contract of ") {
            self.part = Part::Contract;
            self.details.push(line.to_owned());
        } else if let Some(given) = line.strip_prefix("given ") {
            match fact(given) {
                Some(_) => self.details.push(line.to_owned()),
                None => self.unparsed.push(line.to_owned()),
            }
            self.last = Last::Nothing;
        } else if let Some(goal) = line.strip_prefix("goal ").or(line.strip_prefix("by hand ")) {
            self.take_goal(line, goal);
        } else if let Some(inside) = line.strip_prefix("  ") {
            self.take_inside(line, inside);
        } else if self.goals.is_empty() {
            self.unparsed.push(line.to_owned());
        } else {
            self.part = Part::Advice;
            self.details.push(line.to_owned());
        }
    }

    fn take_goal(&mut self, line: &str, goal: &str) {
        let found = goal.split_once(" : ").and_then(|(name, claim)| {
            let (name, at) = match name.split_once(", line ") {
                Some((name, at)) => (name, Some(at.parse().ok()?)),
                None => (name, None),
            };
            (!name.is_empty() && !name.contains(' ')).then_some((name, at, claim))
        });
        let Some((name, at, claim)) = found else {
            self.unparsed.push(line.to_owned());
            return;
        };
        self.goals.push(Goal {
            file: self.file.clone(),
            function: self.function.clone(),
            goal: name.to_owned(),
            line: at,
            claim: claim.to_owned(),
            hypotheses: self.known.clone(),
            hints: Vec::new(),
        });
        self.last = Last::Goal;
        self.unused.clear();
    }

    /// A line of what is known, which is two spaces in.
    fn take_inside(&mut self, line: &str, inside: &str) {
        if let Some(lost) = inside.strip_prefix("-- no longer known: ") {
            for name in lost.split(", ") {
                // Rattle also names those that it never printed, since they say nothing.
                if let Some(index) = self.known.iter().rposition(|it| it.name == name) {
                    self.known.remove(index);
                }
            }
            self.last = Last::Nothing;
        } else if let Some(note) = inside.strip_prefix("-- ") {
            match (&self.last, self.goals.last_mut()) {
                (Last::Goal, Some(goal)) => goal.hints.push(note.to_owned()),
                _ => self.details.push(line.to_owned()),
            }
        } else if inside.starts_with([' ', '|', '}']) {
            // The ways that led here are below the fact that has them.
            match (&self.last, self.known.last_mut()) {
                (Last::Fact, Some(fact)) => {
                    fact.claim.push('\n');
                    fact.claim.push_str(inside);
                    self.unused.push(line.to_owned());
                }
                _ => self.unparsed.push(line.to_owned()),
            }
        } else if let Some(fact) = fact(inside) {
            self.known.push(fact);
            self.unused.push(line.to_owned());
            self.last = Last::Fact;
        } else {
            self.unparsed.push(line.to_owned());
        }
    }
}
