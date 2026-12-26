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
    /// The lines that aren't in a form that we know, as they are and in their order.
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
    /// The trimmed source line for this goal, when its `.rt` file is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_line: Option<String>,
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

/// Lines with where in the text they are.
type Lines = Vec<(usize, String)>;

/// Reads what a step printed.
pub fn parse(printed: &str) -> Report {
    let mut report = Report::default();
    let mut unparsed = Lines::new();
    let mut lines = printed.split('\n').enumerate().peekable();
    while let Some((at, line)) = lines.next() {
        if line.is_empty() {
            continue;
        }
        if let Some(count) = count_of(line) {
            // It is right about how many come before it, or we misread one.
            if count.min(MOST_PRINTED) == report.problems.len() {
                report.omitted = report.omitted.max(count.saturating_sub(MOST_PRINTED));
            } else {
                unparsed.push((at, line.to_owned()));
            }
            continue;
        }
        let Some(message) = line.strip_prefix("error: ") else {
            unparsed.push((at, line.to_owned()));
            continue;
        };
        let mut block = Vec::new();
        while let Some(line) = lines.next_if(|it| {
            !it.1.is_empty() && !it.1.starts_with("error: ") && count_of(it.1).is_none()
        }) {
            block.push(line);
        }
        let (problem, mut unread) = problem((at, line), message, &block);
        report.problems.push(problem);
        unparsed.append(&mut unread);
    }
    unparsed.sort_by_key(|it| it.0);
    report.unparsed = unparsed.into_iter().map(|it| it.1).collect();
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

/// A number in digits alone, without the `+` that `parse` takes too.
fn number(text: &str) -> Option<usize> {
    let is_plain = text.bytes().all(|it| it.is_ascii_digit());
    is_plain.then(|| text.parse().ok())?
}

/// The line that ends a report.
fn count_of(line: &str) -> Option<usize> {
    let (count, what) = line.strip_prefix("found ")?.split_once(' ')?;
    number(count).filter(|_| matches!(what, "error" | "errors"))
}

fn place(text: &str) -> Option<Place> {
    let mut parts = text.splitn(3, ':');
    let file = parts.next()?.to_owned();
    let (line, column) = (number(parts.next()?)?, number(parts.next()?)?);
    Some(Place { file, line, column })
}

/// Whether this is one of the three lines that show a place: the one of the source with its number, or an empty margin around it.
fn is_excerpt(index: usize, line: &str) -> bool {
    if index == 1 {
        return line
            .split_once(' ')
            .is_some_and(|(digits, rest)| number(digits).is_some() && rest.starts_with("| "));
    }
    line.bytes().all(|it| matches!(it, b' ' | b'|' | b'^'))
}

/// The function whose goals are open.
fn function(message: &str) -> Option<&str> {
    let (name, rest) = message.strip_prefix('`')?.split_once('`')?;
    rest.starts_with(" has goals that ").then_some(name)
}

/// What is after the word that starts a goal, and whether it is by hand.
fn goal_start(line: &str) -> Option<(bool, &str)> {
    let goal = line.strip_prefix("goal ").map(|it| (false, it));
    goal.or_else(|| Some((true, line.strip_prefix("by hand ")?)))
}

/// `NAME : CLAIM` or `NAME, line LINE : CLAIM`.
fn goal(text: &str) -> Option<(&str, Option<usize>, &str)> {
    let (word, rest) = text.split_once(' ')?;
    let Some(name) = word.strip_suffix(',') else {
        return Some((name(word)?, None, rest.strip_prefix(": ")?));
    };
    let (line, rest) = rest.strip_prefix("line ")?.split_once(' ')?;
    Some((
        self::name(name)?,
        Some(number(line)?),
        rest.strip_prefix(": ")?,
    ))
}

/// It has no comma, as one follows it in lists.
fn name(word: &str) -> Option<&str> {
    (!word.is_empty() && !word.contains(',')).then_some(word)
}

/// `NAME : TYPE`, or `NAME :` if all of its type is below.
fn fact(line: &str) -> Option<Hypothesis> {
    let (word, rest) = line.split_once(' ')?;
    let claim = rest.strip_prefix(':')?;
    let claim = if claim.is_empty() {
        claim
    } else {
        claim.strip_prefix(' ')?
    };
    Some(Hypothesis {
        name: name(word)?.to_owned(),
        claim: claim.to_owned(),
    })
}

fn problem(first: (usize, &str), message: &str, block: &[(usize, &str)]) -> (Problem, Lines) {
    let mut text = first.1.to_owned();
    for (_, line) in block {
        text.push('\n');
        text.push_str(line);
    }
    let function = function(message);
    let mut problem = Problem {
        message: message.to_owned(),
        place: None,
        function: function.map(ToOwned::to_owned),
        goals: Vec::new(),
        details: Vec::new(),
        text,
    };
    let has_goals = function.is_some() || message == "these invariants of its values aren't proved";
    let mut unparsed = Lines::new();

    // First the place and its line of source, and then what the message goes on with.
    let mut rest = block;
    if let [(_, arrow), below @ ..] = rest
        && let Some(found) = arrow.trim_start_matches(' ').strip_prefix("--> ")
    {
        problem.place = place(found);
        rest = if problem.place.is_none() {
            unparsed.extend(block.iter().map(|it| (it.0, it.1.to_owned())));
            &[]
        } else {
            let shown = below.iter().take(3).enumerate();
            let shown = shown
                .take_while(|(index, it)| is_excerpt(*index, it.1))
                .count();
            below.get(shown..).unwrap_or_default()
        };
    }
    if has_goals {
        let mut reader = Reader {
            file: problem.place.as_ref().map(|it| it.file.clone()),
            function: problem.function.clone(),
            unparsed,
            ..Reader::default()
        };
        for &(at, line) in rest {
            reader.take(at, line);
        }
        unparsed = reader.unparsed;
        unparsed.append(&mut reader.unused);
        if reader.goals.is_empty() {
            let last = block.last().unwrap_or(&first).0;
            unparsed.push((last, "a function has goals, and none is above".to_owned()));
        }
        (problem.goals, problem.details) = (reader.goals, reader.details);
        return (problem, unparsed);
    }
    for &(at, whole) in rest {
        let line = whole.strip_prefix("    ");
        // An error without goals has none, or we misread its message.
        if line
            .and_then(goal_start)
            .and_then(|it| goal(it.1))
            .is_some()
        {
            unparsed.push((at, whole.to_owned()));
        } else {
            problem.details.push(line.unwrap_or(whole).to_owned());
        }
    }
    (problem, unparsed)
}

/// What the lines below a function are about.
#[derive(Default, Clone, Copy, PartialEq)]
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
    /// The facts since the last goal that uses them, which mean that there is another.
    unused: Lines,
    goals: Vec<Goal>,
    details: Vec<String>,
    unparsed: Lines,
}

impl Reader {
    /// Shows a line that we can't read. What belongs to it has to be shown too, and not with what is above it.
    fn refuse(&mut self, at: usize, whole: &str) {
        self.unparsed.push((at, whole.to_owned()));
        self.last = Last::Nothing;
    }

    fn take(&mut self, at: usize, whole: &str) {
        let Some(line) = whole.strip_prefix("    ") else {
            self.refuse(at, whole);
            return;
        };
        match (self.part, goal_start(line)) {
            (Part::Facts, Some((is_by_hand, text))) => match goal(text) {
                Some(it) => self.take_goal(is_by_hand, it),
                None => self.refuse(at, whole),
            },
            (Part::Facts, None) => self.take_fact(at, whole, line),
            // Only goals that we misread could be here.
            (_, Some(_)) => self.refuse(at, whole),
            (part, None) => {
                if part == Part::Contract && line.starts_with("-- the goals of ") {
                    self.part = Part::Facts;
                }
                self.details.push(line.to_owned());
            }
        }
    }

    fn take_fact(&mut self, at: usize, whole: &str, line: &str) {
        if line.starts_with("-- the contract of ") {
            self.part = Part::Contract;
            self.last = Last::Nothing;
            self.details.push(line.to_owned());
        } else if let Some(given) = line.strip_prefix("given ") {
            if fact(given).is_some() {
                self.last = Last::Nothing;
                self.details.push(line.to_owned());
            } else {
                self.refuse(at, whole);
            }
        } else if let Some(inside) = line.strip_prefix("  ") {
            self.take_inside(at, whole, inside);
        } else if self.goals.is_empty() {
            self.refuse(at, whole);
        } else {
            self.part = Part::Advice;
            self.details.push(line.to_owned());
        }
    }

    fn take_goal(&mut self, is_by_hand: bool, (name, line, claim): (&str, Option<usize>, &str)) {
        // Rattle prints what a goal may use only for those of the function's code.
        let hypotheses = if is_by_hand {
            Vec::new()
        } else {
            self.unused.clear();
            self.known.clone()
        };
        self.goals.push(Goal {
            file: self.file.clone(),
            function: self.function.clone(),
            goal: name.to_owned(),
            line,
            claim: claim.to_owned(),
            source_line: None,
            hypotheses,
            hints: Vec::new(),
        });
        self.last = Last::Goal;
    }

    /// A line of what is known, which is two spaces in.
    fn take_inside(&mut self, at: usize, whole: &str, inside: &str) {
        if let Some(lost) = inside.strip_prefix("-- no longer known: ") {
            // Rattle also names those that it never printed, since they say nothing.
            let names = lost.split(' ').map(|it| it.split(',').next());
            let lost: Vec<_> = names.flatten().collect();
            self.known.retain(|it| !lost.contains(&it.name.as_str()));
            self.last = Last::Nothing;
        } else if let Some(note) = inside.strip_prefix("-- ") {
            match (&self.last, self.goals.last_mut()) {
                (Last::Goal, Some(goal)) => goal.hints.push(note.to_owned()),
                _ => self
                    .details
                    .push(whole.strip_prefix("    ").unwrap_or(whole).to_owned()),
            }
        } else if inside.starts_with([' ', '|', '}']) {
            // The ways that led here are below the fact that has them.
            match (&self.last, self.known.last_mut()) {
                (Last::Fact, Some(fact)) => {
                    fact.claim.push('\n');
                    fact.claim.push_str(inside);
                    self.unused.push((at, whole.to_owned()));
                }
                _ => self.refuse(at, whole),
            }
        } else if let Some(fact) = fact(inside) {
            self.known.push(fact);
            self.unused.push((at, whole.to_owned()));
            self.last = Last::Fact;
        } else {
            self.refuse(at, whole);
        }
    }
}
