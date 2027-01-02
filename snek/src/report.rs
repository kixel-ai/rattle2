//! Says what came of a run: a few lines that start with what failed, or JSON with everything.

use crate::repo::Repo;
use serde::Serialize;
use snek::explain::{Record, Why};
use snek::goals::{Goal, Problem, Report};
use snek::ledger::{LedgerRejection, Standing, Target};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

#[cfg(test)]
mod test;

/// How many goals have their facts beside them, and at how many characters each of those facts is cut, if at all.
#[derive(Debug, Clone, Copy)]
struct Room {
    goals: usize,
    width: Option<usize>,
}

/// For a trial of a whole crate, where most who read it pick one function next.
const BROAD: Room = Room {
    goals: 3,
    width: Some(240),
};

/// With `--only`, for someone who answers these goals now.
const NARROW: Room = Room {
    goals: 12,
    width: None,
};

/// Facts that every function has, and that no goal alone needs to be read with.
const EVERYWHERE: [&str; 3] = ["this-call", "target", "target-width"];

/// Where a crate is, and what is known of it.
#[derive(Debug, Serialize)]
pub struct Line {
    #[serde(rename = "crate")]
    pub folder: String,
    pub target: Option<Target>,
    #[serde(flatten)]
    pub standing: Standing,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub foreign_image_unchecked: bool,
    /// What the Rust of this MIR is worth, where that is less than the MIR is. No Rust is proven, and tests check all of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rust: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejection: Option<String>,
}

impl Line {
    /// Says so of a program that is proven, if Rust stands in for crates that its proof used.
    pub fn with_rust(mut self, has_stand_ins: bool) -> Self {
        let is_program = matches!(&self.standing, Standing::Proven(it) if it.mir().is_some());
        if has_stand_ins && is_program {
            self.rust = Some(rattle_lower::stand_ins::CONDITIONAL);
        }
        self
    }

    /// Splits what the ledger says of a claim, whose steps may not be able to show it at all.
    pub fn new(
        folder: String,
        target: Option<Target>,
        settled: Result<Standing, LedgerRejection>,
    ) -> Self {
        let (standing, rejection) = match settled {
            Ok(it) => (it, None),
            Err(why) => (Standing::rejected(), Some(why.to_string())),
        };
        Line {
            folder,
            target,
            standing,
            foreign_image_unchecked: false,
            rust: None,
            rejection,
        }
    }

    fn describe(&self, folders: &BTreeMap<String, String>) -> String {
        match &self.rejection {
            Some(why) => format!("REJECTED, as its plan is wrong: {why}"),
            None => {
                let mut text = describe(&self.standing, self.target, folders);
                if self.foreign_image_unchecked {
                    text.push_str(" (foreign image and axioms unchecked)");
                }
                if let Some(rust) = self.rust {
                    let _ = write!(text, "; its Rust, which is only tested: {rust}");
                }
                text
            }
        }
    }
}

/// A step that failed, with what it printed.
#[derive(Debug, Serialize)]
pub struct Failure {
    pub step: String,
    /// The crate that the step is of.
    #[serde(skip)]
    pub crate_name: String,
    /// Whether that is with its tests, which `check` leaves out.
    #[serde(skip)]
    pub has_tests: bool,
    /// The sandbox's own error, which says nothing about the crate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub broken: Option<String>,
    #[serde(flatten)]
    pub report: Report,
    /// The file with all that it printed.
    pub log: String,
    #[serde(skip)]
    pub text: String,
}

/// Something that a step printed though it passed.
#[derive(Debug, Serialize)]
pub struct Note {
    pub step: String,
    pub text: String,
}

/// What came of `check` or `prove`.
#[derive(Debug, Serialize)]
pub struct Outcome {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runner_warning: Option<&'static str>,
    pub foreign_image_unchecked: bool,
    pub ok: bool,
    #[serde(skip)]
    pub dependencies: crate::checked::Dependencies,
    /// Whether it is a trial of just some functions.
    #[serde(skip)]
    pub is_narrow: bool,
    pub ran: Vec<String>,
    pub reused: usize,
    pub crates: Vec<Line>,
    pub failures: Vec<Failure>,
    pub notes: Vec<Note>,
    /// The files of this checkout that it wrote.
    pub wrote: Vec<String>,
    /// Those that it deleted there, as no proof writes them any more.
    pub deleted: Vec<String>,
    /// Those that have something else than what it proved.
    pub differs: Vec<String>,
    /// The names of the programs with those.
    pub outdated: BTreeSet<String>,
}

impl Outcome {
    /// That of a run of nothing.
    pub fn new() -> Self {
        Outcome {
            foreign_image_unchecked: false,
            runner_warning: None,
            ok: true,
            dependencies: crate::checked::Dependencies::default(),
            is_narrow: false,
            ran: Vec::new(),
            reused: 0,
            crates: Vec::new(),
            failures: Vec::new(),
            notes: Vec::new(),
            wrote: Vec::new(),
            deleted: Vec::new(),
            differs: Vec::new(),
            outdated: BTreeSet::new(),
        }
    }

    /// Adds what came of a second run after this one.
    pub fn extend(&mut self, then: Outcome) {
        self.ok &= then.ok;
        self.is_narrow |= then.is_narrow;
        self.foreign_image_unchecked |= then.foreign_image_unchecked;
        self.dependencies.steps.extend(then.dependencies.steps);
        self.dependencies.objects.extend(then.dependencies.objects);
        self.ran.extend(then.ran);
        self.reused = self.reused.saturating_add(then.reused);
        self.crates.extend(then.crates);
        self.failures.extend(then.failures);
        self.notes.extend(then.notes);
        self.wrote.extend(then.wrote);
        self.deleted.extend(then.deleted);
        self.differs.extend(then.differs);
        self.outdated.extend(then.outdated);
    }
}

/// Where the sandbox's `/crates/NAME` is for the user.
pub fn outside(path: &str, folders: &BTreeMap<String, String>) -> String {
    let inside = path
        .strip_prefix("crates/")
        .and_then(|it| it.split_once('/'));
    let found = inside.and_then(|(name, file)| Some(format!("{}/{file}", folders.get(name)?)));
    found.unwrap_or_else(|| path.to_owned())
}

/// Gives each problem the path that the user has for its file.
pub fn move_outside(report: &mut Report, folders: &BTreeMap<String, String>) {
    for problem in &mut report.problems {
        if let Some(place) = &mut problem.place {
            place.file = outside(&place.file, folders);
        }
        for line in &mut problem.details {
            for (name, folder) in folders {
                *line = line.replace(&format!("crates/{name}/"), &format!("{folder}/"));
            }
        }
        for goal in &mut problem.goals {
            goal.file = goal.file.as_ref().map(|it| outside(it, folders));
        }
    }
}

/// Read each source at most once per failure, including those we cannot find.
pub fn attach_sources(report: &mut Report, mut read: impl FnMut(&str) -> Option<String>) {
    let mut files = BTreeMap::new();
    for goal in report.problems.iter_mut().flat_map(|it| &mut it.goals) {
        let (Some(file), Some(line)) = (goal.file.as_deref(), goal.line) else {
            continue;
        };
        if file.ends_with(".rt") {
            let source = files.entry(file).or_insert_with(|| read(file));
            goal.source_line = source
                .as_ref()
                .and_then(|it| Some(it.lines().nth(line.checked_sub(1)?)?.trim().to_owned()));
        }
    }
}

fn describe(
    standing: &Standing,
    target: Option<Target>,
    folders: &BTreeMap<String, String>,
) -> String {
    match standing {
        Standing::Proven(it) => match it.mir() {
            Some(mir) => format!("proven (Rattle's MIR, {:.12})", mir.to_string()),
            None => "proven (Rattle's MIR)".to_owned(),
        },
        Standing::Conditional(it) if it.list().is_none() && it.foreign().is_empty() => {
            "conditional (Rattle's MIR)".to_owned()
        }
        Standing::Conditional(it) if it.list().is_none() => format!(
            "conditional (Rattle's MIR, if the contracts of the functions without a body in {} hold)",
            it.foreign().join(" and ")
        ),
        Standing::Conditional(it) => format!(
            "conditional (Rattle's MIR, if all {} axioms about foreign code hold: {})",
            it.axioms().len(),
            it.axioms().join(", ")
        ),
        Standing::Tested(_) if target == Some(Target::Hosted) => "tested (mir2llvm)".to_owned(),
        Standing::Tested(_) => "tested (Rattle's own binary)".to_owned(),
        Standing::Trial(it) if it.only().is_empty() => {
            "trial passed, which proves nothing".to_owned()
        }
        Standing::Trial(it) => {
            let only: Vec<_> = it.only().iter().map(|it| format!("`{it}*`")).collect();
            format!(
                "trial of {} passed, which proves nothing, and didn't look at what those call",
                only.join(" and ")
            )
        }
        Standing::Stale(it) => {
            let changed: Vec<_> = it.changed().iter().map(|it| outside(it, folders)).collect();
            let was = format!("{:?}", it.was()).to_lowercase();
            let why = if changed.is_empty() {
                "is no longer in the cache".to_owned()
            } else {
                format!("changed: {}", changed.join(", "))
            };
            format!("stale (was {was}; {} {why})", it.step())
        }
        Standing::Unproved => "compiled, and unproved".to_owned(),
        Standing::Answered => "the interpreter answered".to_owned(),
        Standing::Failed { steps, blocked } => match (steps.is_empty(), blocked.is_empty()) {
            (false, _) => format!("FAILED at {}", steps.join(", ")),
            (true, false) => format!("not proven, as {} didn't run", blocked.join(", ")),
            // Only a rejected claim has neither, and `Line::describe` says why.
            (true, true) => "REJECTED".to_owned(),
        },
        _ => "unknown".to_owned(),
    }
}

/// Cuts a fact or a claim, and says so.
fn cut(text: &str, width: Option<usize>) -> String {
    match width.and_then(|it| text.char_indices().nth(it)) {
        Some((at, _)) => format!("{} …", text.split_at(at).0),
        None => text.to_owned(),
    }
}

/// What is known at this goal, but for what the one above it already shows.
fn facts(text: &mut String, before: Option<&Goal>, goal: &Goal, room: Room) {
    let before = before.map_or(&[][..], |it| &it.hypotheses);
    let lost: Vec<_> = before
        .iter()
        .filter(|old| !goal.hypotheses.iter().any(|it| it.name == old.name))
        .map(|it| it.name.as_str())
        .collect();
    if !lost.is_empty() {
        let _ = writeln!(text, "    -- no longer known: {}", lost.join(", "));
    }
    for fact in &goal.hypotheses {
        let is_plain = room.width.is_some() && EVERYWHERE.contains(&fact.name.as_str());
        if !is_plain && !before.contains(fact) {
            let claim = cut(&fact.claim, room.width).replace('\n', "\n    ");
            let _ = writeln!(text, "    known.{} : {claim}", fact.name);
        }
    }
}

fn starts_answer(line: &str) -> bool {
    line.ends_with("like this:")
}

/// The start of an answer to a goal, in the form that Rattle shows for one of them.
fn stub(crate_name: &str, function: &str, goal: &Goal, binders: &str) -> [String; 3] {
    let name = format!("{function}-{}", goal.goal);
    [
        format!("from Rattle.{crate_name}.crate.needs use {name}-goal"),
        format!("pub {name} {{𝓁}} : {name}-goal {{𝓁}}"),
        format!("{name} {binders} = grind_qf"),
    ]
}

/// How Rattle says to answer the goals. It shows that for one of them, so the others that have their facts here follow.
fn answers(text: &mut String, crate_name: &str, it: &Problem, shown: &[Goal]) {
    let advice = it.details.iter().skip_while(|it| !starts_answer(it));
    let advice: Vec<_> = advice.map(|it| it.trim()).collect();
    for line in it.details.iter().skip_while(|it| !starts_answer(it)) {
        let _ = writeln!(text, "  {}", line.trim_end());
    }
    let Some(function) = &it.function else { return };
    // If Rattle answers none of them in the form that we know, its own words above are all that we can say.
    // The answer of a generic function takes its generics too, so what it takes is the same for all of its goals.
    let model = shown.iter().find_map(|goal| {
        let binders = ["known", "generics known"].into_iter().find(|binders| {
            let stub = stub(crate_name, function, goal, binders);
            stub.iter().all(|line| advice.contains(&line.as_str()))
        })?;
        Some((goal, binders))
    });
    let Some((model, binders)) = model else {
        return;
    };
    // A fact of nobody's own proof has another form, which Rattle shows for it.
    let others = shown
        .iter()
        .filter(|it| it.goal != model.goal && !it.hypotheses.is_empty());
    for line in others.flat_map(|it| stub(crate_name, function, it, binders)) {
        let _ = writeln!(text, "    {line}");
    }
}

/// How many goals of each function of each crate are shown without what they may use.
type Hidden<'a> = BTreeMap<(&'a str, bool), BTreeMap<&'a str, usize>>;

/// Says which functions have those, and how to see them.
fn hint(text: &mut String, hidden: &Hidden<'_>) {
    for ((crate_name, has_tests), functions) in hidden {
        let _ = writeln!(text, "{crate_name} has goals without their facts above:");
        for (function, count) in functions {
            let _ = writeln!(text, "  {function}: {count}");
        }
        if *has_tests {
            // Any of them may be a test, which no `--only` finds.
            let _ = writeln!(
                text,
                "to see them: read the log, as `just check` skips tests"
            );
            continue;
        }
        let names: Vec<_> = functions.keys().copied().collect();
        let _ = writeln!(
            text,
            "to see them: just check {crate_name} --only {}",
            names.join(",")
        );
    }
}

/// What a step that failed without a known error is shown with: how it ended, and what ran in the sandbox.
pub fn ended(step: &str, status: u8, command: &[String]) -> String {
    let is_plain = |it: char| it.is_ascii_alphanumeric() || "-_./=:,+@%".contains(it);
    let words: Vec<_> = command
        .iter()
        .map(|it| {
            if !it.is_empty() && it.chars().all(is_plain) {
                it.clone()
            } else {
                format!("'{}'", it.replace('\'', "'\\''"))
            }
        })
        .collect();
    format!(
        "{step} exited with status {status}, from this command in the sandbox: {}",
        words.join(" ")
    )
}

/// Prints an error, and what each of its goals may use while there is room for more goals.
fn problem<'a>(
    text: &mut String,
    failure: &'a Failure,
    it: &'a Problem,
    room: &mut Room,
    hidden: &mut Hidden<'a>,
) {
    let place = it
        .place
        .as_ref()
        .map(|it| format!("{}:{}:{}: ", it.file, it.line, it.column));
    let _ = writeln!(text, "error: {}{}", place.unwrap_or_default(), it.message);
    let (shown, rest) = it.goals.split_at(room.goals.min(it.goals.len()));
    room.goals = room.goals.saturating_sub(shown.len());
    // What an invariant is about, and the contracts of closures.
    if room.width.is_none() && !shown.is_empty() {
        for line in it.details.iter().take_while(|it| !starts_answer(it)) {
            let _ = writeln!(text, "  {}", line.trim_end());
        }
    }
    let mut before = None;
    for (index, goal) in it.goals.iter().enumerate() {
        // Rattle prints no facts for one by hand, which doesn't mean that they are lost.
        if index < shown.len() && !goal.hypotheses.is_empty() {
            facts(text, before, goal, *room);
            before = Some(goal);
        }
        let line = goal
            .line
            .map(|it| format!(", line {it}"))
            .unwrap_or_default();
        let _ = writeln!(text, "  goal {}{line} : {}", goal.goal, goal.claim);
        if let Some(source) = &goal.source_line {
            let _ = writeln!(text, "    | {source}");
        }
        for hint in &goal.hints {
            let _ = writeln!(text, "    -- {hint}");
        }
    }
    if !shown.is_empty() {
        answers(text, &failure.crate_name, it, shown);
    }
    if !rest.is_empty() {
        if let Some(function) = &it.function {
            let functions = hidden
                .entry((&failure.crate_name, failure.has_tests))
                .or_default();
            let count = functions.entry(function).or_default();
            *count = count.saturating_add(rest.len());
        }
        let _ = writeln!(
            text,
            "  the log has what {} of these goals may use",
            rest.len()
        );
    }
    if it.goals.is_empty() {
        for line in &it.details {
            let _ = writeln!(text, "  {}", line.trim_end());
        }
    }
}

impl Outcome {
    /// The short answer.
    pub fn text(&self, folders: &BTreeMap<String, String>) -> String {
        let mut text = String::new();
        if let Some(warning) = self.runner_warning {
            let _ = writeln!(text, "{warning}");
        }
        if self.foreign_image_unchecked {
            text.push_str(
                "WARNING: [foreign] images and their axiom lists were not checked on this host.\n",
            );
        }
        // Two steps may refuse the same line. Two crates may lack the same prefix, and then have other names.
        let mut said = BTreeSet::new();
        let mut room = if self.is_narrow { NARROW } else { BROAD };
        let mut hidden = Hidden::new();
        for failure in &self.failures {
            if let Some(why) = &failure.broken {
                let _ = writeln!(
                    text,
                    "BROKEN {}, which says nothing about the crate: {why}",
                    failure.step
                );
            }
            for it in &failure.report.problems {
                if said.insert((&it.text, &it.details)) {
                    problem(&mut text, failure, it, &mut room, &mut hidden);
                }
            }
            if failure.report.omitted > 0 {
                let _ = writeln!(
                    text,
                    "Rattle has {} more errors that it doesn't print",
                    failure.report.omitted
                );
            }
            if !failure.report.unparsed.is_empty() {
                let _ = writeln!(
                    text,
                    "snek can't read this part of what {} printed:",
                    failure.step
                );
                for line in &failure.report.unparsed {
                    let _ = writeln!(text, "{line}");
                }
            }
            if let Some(name) = failure.step.strip_suffix(".print") {
                let file = outside(&format!("crates/{name}/snek.toml"), folders);
                let _ = writeln!(text, "{file} names the functions that it prints and runs");
            }
            if failure.broken.is_none() {
                let _ = writeln!(
                    text,
                    "all that {} printed, with what each goal may use: {}\n",
                    failure.step, failure.log
                );
            }
        }
        if !self.is_narrow {
            hint(&mut text, &hidden);
        }
        for note in &self.notes {
            let _ = writeln!(text, "{} printed: {}", note.step, note.text.trim_end());
        }
        let (good, bad): (Vec<_>, Vec<_>) =
            self.crates.iter().partition(|it| it.standing.is_good());
        for line in bad.into_iter().chain(good) {
            let _ = writeln!(text, "{}: {}", line.folder, line.describe(folders));
        }
        for file in &self.differs {
            let _ = writeln!(text, "DIFFERS {file} isn't what was proved");
        }
        if !self.differs.is_empty() {
            let names: Vec<_> = self.outdated.iter().map(String::as_str).collect();
            let _ = writeln!(
                text,
                "`snek prove --write {}` writes these files",
                names.join(" ")
            );
        }
        for file in &self.wrote {
            let _ = writeln!(text, "wrote {file}");
        }
        for file in &self.deleted {
            let _ = writeln!(text, "deleted {file}");
        }
        let steps = if self.ran.len() == 1 { "step" } else { "steps" };
        let _ = writeln!(
            text,
            "{} {steps} ran, {} reused",
            self.ran.len(),
            self.reused
        );
        text
    }
}

/// The ledger, with one line for each crate and target.
pub fn ledger(lines: &[Line], folders: &BTreeMap<String, String>) -> String {
    let mut text = String::new();
    // What needs work first.
    let rank = |it: &Line| match it.standing {
        Standing::Failed { .. } => 0,
        Standing::Stale(_) => 1,
        Standing::Unknown => 2,
        _ => 3,
    };
    let mut lines: Vec<_> = lines.iter().collect();
    lines.sort_by_key(|it| rank(it));
    for line in lines {
        let target = line.target.map_or("", Target::as_str);
        let _ = writeln!(text, "{} {target}: {}", line.folder, line.describe(folders));
    }
    text
}

/// Why the steps of a crate's last run here ran, those that did first.
pub fn explain(
    folder: &str,
    target: Target,
    record: &Record,
    folders: &BTreeMap<String, String>,
) -> String {
    let was = format!("{:?}", record.was).to_lowercase();
    let mut text = format!("{folder} {target}: the last run here ended as {was}\n");
    let (reused, ran): (Vec<_>, Vec<_>) = record.steps.iter().partition(|it| it.why == Why::Reused);
    for step in ran {
        let why = match &step.why {
            Why::New => "it hadn't run here before, nor anywhere with these inputs".to_owned(),
            Why::Changed { inputs } => {
                let inputs: Vec<_> = inputs.iter().map(|it| outside(it, folders)).collect();
                format!("changed: {}", inputs.join(", "))
            }
            Why::Damaged { reason } => {
                format!("its inputs are the same, but its entry in the cache was damaged: {reason}")
            }
            Why::Absent => {
                "its inputs are the same, but no run with them had passed, or the cache no longer has it"
                    .to_owned()
            },
            Why::Asked => "its inputs are the same, but this run explicitly asked for it".to_owned(),
            _ => "a trial always runs".to_owned(),
        };
        let word = if step.has_failed { "failed" } else { "ran" };
        let _ = writeln!(text, "  {word} {}: {why}", step.name);
    }
    if !reused.is_empty() {
        let names: Vec<_> = reused.iter().map(|it| it.name.as_str()).collect();
        let _ = writeln!(
            text,
            "  reused, as a run with the same inputs had passed: {}",
            names.join(", ")
        );
    }
    text
}

/// Keeps what a step printed, and says where.
pub fn log(repo: &Repo, step: &str, text: &str) -> anyhow::Result<String> {
    let path = repo.log(step);
    crate::repo::write(&path, text.as_bytes())?;
    Ok(path
        .strip_prefix(&repo.root)
        .unwrap_or(&path)
        .display()
        .to_string())
}
