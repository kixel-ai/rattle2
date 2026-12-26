//! The steps that check, prove, test or build some crates, and what those steps would show.
//!
//! They run Rattle's command line as its own Bazel rules do (`bazel/proofs.bzl` and `bazel/dev.bzl`). A step's sandbox has
//! its inputs and nothing else, so a file that isn't listed here can't change what it does without anyone noticing.

use crate::Digest;
use crate::answers::{self, Wanted};
use crate::bench::{self, Programs};
use crate::manifest::{self, LIBRARY};
use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

#[cfg(test)]
mod test;

/// Rattle's command line, in the sandbox of each step.
pub(crate) const RATTLE: &str = "/stdlib/rattle";
/// The threads that Rattle's Bazel rules give a proof.
const THREADS: &str = "12";
/// What a step that measures programs writes.
pub const MEASURED: &str = "/proofs/measured";
/// Where a step has the result of linking the foreign code.
const IMAGE: &str = "/image";
/// How many bytes of stack that code can count on. A TLS handshake needs more than Rattle's own 100 KiB.
const FOREIGN_STACK: &str = "1048576";

/// Something that can be proved: a folder with src/, specs/, lemmas/ and proofs/.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crate {
    /// Where it is, for people.
    pub folder: String,
    /// All files that Rattle may see, by their paths in the folder.
    pub files: BTreeMap<String, Digest>,
    /// The names of the crates that it can use, and of all that those use.
    pub below: Vec<String>,
    /// Whether it may declare functions that it has no body for, of C, of Rust or of Rattle. Its proof takes their contracts as given.
    pub is_foreign: bool,
    /// Those of its files that only its program has, if it is a library too.
    pub of_program: BTreeSet<String>,
}

impl Crate {
    /// The name that Rattle has for it.
    pub fn name(&self) -> &str {
        manifest::name_of(&self.folder)
    }

    /// The same as only a library, which is all that a crate above it or its tests have of it.
    fn library(&self) -> Self {
        let mut it = self.clone();
        it.files.retain(|path, _| !self.of_program.contains(path));
        it
    }

    fn has(&self, file: &str) -> bool {
        self.files.contains_key(file)
    }

    fn below(&self, folder: &str) -> Vec<(String, Digest)> {
        let files = self.files.iter();
        let mut files: Vec<_> = files
            .filter(|it| {
                it.0.strip_prefix(folder)
                    .is_some_and(|it| it.starts_with('/'))
            })
            .map(|(path, digest)| (path.clone(), *digest))
            .collect();
        // Rattle has always been given a folder's files before what sorts after its name.
        files.sort_by(|a, b| a.0.split('/').cmp(b.0.split('/')));
        files
    }
}

/// How Rattle compiles a program from its proven MIR.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Level {
    /// As it does by default.
    Default,
    /// To run as fast as it can.
    O3,
}

/// The foreign code of a program, as the `[foreign]` of its `snek.toml` has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foreign {
    /// The script that links the image, by its path in the checkout.
    pub image: String,
    /// The files that it is made of, by theirs, with the script.
    pub sources: BTreeMap<String, Digest>,
    /// The path of the committed list of axioms in the crate's folder, and that file if it is there.
    pub axioms: (String, Option<Digest>),
    /// How many bytes of stack that code can count on.
    pub stack: u32,
}

/// What to do with some crates.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Mode {
    /// Prove them.
    Prove {
        /// How to compile the last one, a program, from its proven MIR too, if at all.
        executable: Option<Level>,
    },
    /// Prove the last one, a library, with its tests, and run those.
    Tests,
    /// Compile the last one, a program, and prove nothing.
    Unproved,
    /// Compile the last one, a program, and print the MIR of this function and of all that it calls. This proves nothing.
    Entry {
        /// Its path, such as `spike::sum`.
        path: String,
    },
    /// Compile the last one, a program, with a compiler that marks where each statement of MIR is written, and print the MIR
    /// of some functions. This proves nothing.
    Marks {
        /// A file with their paths, one a line.
        functions: Digest,
    },
    /// Compile the last one, and write what its foreign code is linked with. This proves nothing.
    Foreign,
    /// Link the foreign code of the last one, a program, and prove it, given just the axioms that are committed.
    Linked(Foreign),
    /// Add the last one to its image, which is the result of that link.
    Joined {
        /// That file.
        image: Digest,
        /// The crates or functions whose contracts a verdict may take as axioms. Without a list, nothing is proved.
        axioms: Option<Vec<String>>,
    },
    /// Only compile the MIR of the last one, which has the names of all its functions. This proves nothing.
    Bodies,
    /// Try the proofs of the last one.
    Trial {
        /// Only of the functions whose names start with one of these, if there are any, and not of what those call.
        only: Vec<String>,
    },
}

/// Which step this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Kind {
    /// Reads what other crates are checked against.
    Interface,
    /// Compiles the crate's MIR.
    Bodies,
    /// Checks its contracts, which others' proofs rely on.
    Contracts,
    /// Checks its proofs.
    Theorem,
    /// Checks its MIR's types, without which a library isn't proved.
    Typing,
    /// Links the theorems of a program and all below it, and writes the MIR or the executable that this covers.
    Verdict,
    /// Reports what is unproved, and gives nothing that a proof could use.
    Trial,
    /// Compiles with no proof.
    Build,
    /// Lists the tests.
    TestList,
    /// Runs them.
    Test,
    /// Lists what the macros of a program wrote.
    Expand,
    /// Prints what we translate, and the MIR that each function for the interpreter reaches.
    Print,
    /// Runs one of those in the interpreter.
    Answers,
    /// Compiles a program or a library with exports, for the link of its foreign code.
    Object,
    /// Lists the names that the foreign code has to have.
    Imports,
    /// Writes the Rust that a crate's calls to Rust go through.
    Shims,
    /// Adds what an `Object` step compiled to its image.
    Link,
    /// Prints the MIR of one function, and of all that it calls.
    Entry,
    /// Prints the MIR of some, with marks for where each statement is written, and which line each mark is.
    Marks,
    /// Counts the instructions of a program.
    Count,
    /// Times programs.
    Time,
    /// Links the foreign code, with a script of ours outside of the sandbox.
    Image,
    /// Compares the axioms of a verdict with the committed ones.
    Axioms,
}

impl Kind {
    /// The step of Rattle's that it runs, if it is part of what makes a crate proven.
    pub fn proof(self) -> Option<&'static str> {
        Some(match self {
            Kind::Interface => "interface",
            Kind::Bodies => "bodies",
            Kind::Contracts => "contracts",
            Kind::Theorem => "theorem",
            Kind::Typing => "typing",
            Kind::Verdict => "verdict",
            _ => return None,
        })
    }

    /// Whether a proof that takes axioms may wait for it too. It adds nothing to what is proven.
    pub fn serves_foreign(self) -> bool {
        matches!(
            self,
            Kind::Object | Kind::Imports | Kind::Shims | Kind::Image | Kind::Axioms
        )
    }

    /// Whether another run may use what it made. A trial starts from AnTT's own cache, which has made AnTT accept false
    /// statements, and how long a program takes is never the same.
    pub fn is_reusable(self) -> bool {
        !matches!(self, Kind::Trial | Kind::Time)
    }
}

/// A step's place in its plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct StepId(pub(crate) usize);

/// Where an input comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum From {
    /// A file of ours.
    File(Digest),
    /// The output of that path of an earlier step.
    Step(StepId),
}

/// One command in a sandbox of its own.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub struct Step {
    /// Which step it is.
    pub kind: Kind,
    /// The crate that it is about.
    pub crate_name: String,
    /// What it runs.
    pub command: Vec<String>,
    /// What it reads, by the path in its sandbox.
    pub inputs: BTreeMap<String, From>,
    /// What it writes.
    pub outputs: Vec<String>,
    /// Whether it also sees Rattle's checkout.
    pub has_checkout: bool,
    /// AnTT's cache, which only a trial may keep for the next one.
    pub kept: Option<String>,
}

impl Step {
    /// What people call it, such as `moq_wire.theorem`.
    pub fn name(&self) -> String {
        let kind = match self.kind {
            Kind::Interface => "interface",
            Kind::Bodies => "bodies",
            Kind::Contracts => "contracts",
            Kind::Theorem => "theorem",
            Kind::Typing => "typing",
            Kind::Verdict if self.command.iter().any(|it| it == "--mir") => "mir",
            Kind::Verdict => "executable",
            Kind::Trial => "trial",
            Kind::Build => "build",
            Kind::TestList => "test-list",
            Kind::Test => "test",
            Kind::Expand => "expand",
            Kind::Print => "print",
            Kind::Answers => "answers",
            Kind::Object => "object",
            Kind::Imports => "imports",
            Kind::Shims => "shims",
            Kind::Link => "link",
            Kind::Entry => "entry",
            Kind::Marks => "marks",
            Kind::Count => "count",
            Kind::Time => "time",
            Kind::Image => "image",
            Kind::Axioms => "axioms",
        };
        format!("{}.{kind}", self.crate_name)
    }
}

/// What its steps show if they all pass.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Claim {
    /// Rattle proves the crate's MIR.
    Proven {
        /// Where the MIR of a program is, which the verdict wrote.
        mir: Option<(StepId, String)>,
    },
    /// Rattle proves the crate's MIR, given contracts of foreign functions that nothing proves.
    Conditional {
        /// The crates that declare those functions.
        foreign: Vec<String>,
        /// Where the list of them is, which the verdict wrote for a program.
        axioms: Option<(StepId, String)>,
    },
    /// Rattle's own binary passes the crate's tests.
    Tested {
        /// Where the tests' own report is.
        report: (StepId, String),
    },
    /// A trial of these functions, or of all, found nothing.
    Trial {
        /// The prefixes of their names, or none for all.
        only: Vec<String>,
    },
    /// It compiles.
    Unproved,
    /// The interpreter's answers were written down.
    Answered {
        /// Where the MIR to translate and its interface are.
        printed: (StepId, String),
        /// Where the answers of each function are.
        ran: Vec<(StepId, String)>,
    },
}

/// A claim about a crate, and the steps that it rests on.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Aim {
    /// The crate's folder.
    pub folder: String,
    /// What is claimed.
    pub claim: Claim,
    /// All of these have to pass.
    pub needs: Vec<StepId>,
}

/// A file that outlives the run.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Export {
    /// Its name in the folder of proofs.
    pub name: String,
    /// The step that writes it.
    pub step: StepId,
    /// Its path in that step's sandbox.
    pub path: String,
}

/// Why some crates have no plan.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// What is wrong with their names.
    Manifest(manifest::Error),
    /// This one has neither root.
    NoRoot(String),
    /// This one is a program, and not the last.
    ProgramBelow(String),
    /// This one is no program, and the mode needs one.
    NotAProgram(String),
    /// This one is no library, and the mode needs one.
    NotALibrary(String),
    /// This one uses a crate that doesn't come before it.
    NotBelow(String, String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Manifest(it) => it.fmt(f),
            Error::NoRoot(it) => write!(f, "{it} has neither src/lib.rt nor src/main.rt"),
            Error::ProgramBelow(it) => {
                write!(f, "{it} is a program, so it has to be the last crate")
            }
            Error::NotAProgram(it) => write!(f, "{it} is not a program"),
            Error::NotALibrary(it) => write!(f, "{it} is a program, and its tests need a library"),
            Error::NotBelow(it, dep) => {
                write!(f, "{it} uses `{dep}`, which doesn't come before it")
            }
        }
    }
}

impl core::error::Error for Error {}

impl core::convert::From<manifest::Error> for Error {
    fn from(error: manifest::Error) -> Self {
        Error::Manifest(error)
    }
}

/// The logic that proofs may import: the names of its libraries, each after those that it imports.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Logic {
    /// What crates are proved with.
    pub crates: Vec<String>,
    /// What a verdict is, which adds our model of Linux.
    pub linux: Vec<String>,
}

/// The files of Rattle's own that run a crate's tests, and ours that print what we translate and that join crates' MIR.
#[derive(Debug, Clone, Default)]
pub struct Tools {
    /// By their paths in the sandbox.
    pub harness: BTreeMap<String, Digest>,
    /// The same.
    pub printing: BTreeMap<String, Digest>,
    /// The same.
    pub joining: BTreeMap<String, Digest>,
    /// The same, of the compiler that marks its MIR.
    pub marking: BTreeMap<String, Digest>,
}

/// What to print of a proven program.
#[derive(Debug, Clone)]
pub struct Printing {
    /// Which functions.
    pub wanted: Wanted,
    /// The inputs of each function that has some, by its path.
    pub cases: BTreeMap<String, Digest>,
}

/// The steps, each after those that it needs, and what they show.
#[derive(Debug, Clone, Default)]
pub struct Plan {
    steps: Vec<Step>,
    index: BTreeMap<Step, StepId>,
    aims: Vec<Aim>,
    newest: usize,
    exports: Vec<Export>,
    /// By their folders, the libraries that it has all steps of. Most are below many crates.
    libraries: BTreeMap<String, Vec<Library>>,
}

/// A library that was planned, with all that its steps were made of.
#[derive(Debug, Clone)]
struct Library {
    it: Crate,
    below: Vec<Planned>,
    logic: Logic,
    is_trial: bool,
    planned: Planned,
}

/// How a crate takes part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Library,
    /// One that keeps its tests.
    Tested,
    Program,
}

/// A crate, with the steps that others need of it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Planned {
    name: String,
    /// What its files in the sandbox are called.
    stem: String,
    role: Role,
    is_foreign: bool,
    interface: Option<StepId>,
    bodies: Option<StepId>,
    contracts: Option<StepId>,
    theorem: Option<StepId>,
    typing: Option<StepId>,
}

/// Those of the crates so far that this one can use.
fn below(it: &Crate, planned: &[Planned]) -> Vec<Planned> {
    let used = planned
        .iter()
        .filter(|other| it.below.contains(&other.name));
    used.cloned().collect()
}

/// The names of the crates that may declare functions without a body: one and those that it uses.
fn foreign_of<'a>(below: &'a [Planned], own: impl IntoIterator<Item = &'a Planned>) -> Vec<String> {
    let foreign = below.iter().chain(own).filter(|it| it.is_foreign);
    foreign.map(|it| it.name.clone()).collect()
}

/// What a library's proof shows. It takes the contracts of the foreign functions that it or those below it call as given.
fn claim_of(below: &[Planned], own: &Planned) -> Claim {
    let foreign = foreign_of(below, [own]);
    match foreign.is_empty() {
        false => Claim::Conditional {
            foreign,
            axioms: None,
        },
        true => Claim::Proven { mir: None },
    }
}

impl Planned {
    /// The steps that prove it, and nothing below it.
    fn proof(&self) -> impl Iterator<Item = StepId> {
        let steps = [
            self.interface,
            self.bodies,
            self.contracts,
            self.theorem,
            self.typing,
        ];
        steps.into_iter().flatten()
    }

    fn file(&self, extension: &str) -> String {
        format!("/proofs/{}.{extension}", self.stem)
    }
}

/// The crates of the standard library, each after those that it uses.
fn library() -> Vec<&'static str> {
    fn visit(name: &'static str, found: &mut Vec<&'static str>) {
        let deps = LIBRARY
            .iter()
            .find(|it| it.0 == name)
            .map_or(&[][..], |it| it.1);
        for dep in deps {
            visit(dep, found);
        }
        if !found.contains(&name) {
            found.push(name);
        }
    }
    let mut found = Vec::new();
    visit("std", &mut found);
    found
}

fn in_library(name: &str, extension: &str) -> String {
    format!("/stdlib/crates/{name}.{extension}")
}

fn words<const N: usize>(list: [&str; N]) -> Vec<String> {
    list.map(ToOwned::to_owned).into()
}

fn each(option: &str, files: impl IntoIterator<Item = String>) -> Vec<String> {
    files
        .into_iter()
        .flat_map(|it| [option.to_owned(), it])
        .collect()
}

/// A command and its inputs, while they are put together.
struct Draft {
    kind: Kind,
    crate_name: String,
    command: Vec<String>,
    inputs: BTreeMap<String, From>,
}

impl Draft {
    /// A step of Rattle's command line that writes this output.
    fn new(kind: Kind, step: &str, of: &Planned, output: &str) -> Self {
        let command = words([RATTLE, step, "--output", output]);
        Draft {
            kind,
            crate_name: of.stem.clone(),
            command,
            inputs: BTreeMap::new(),
        }
    }

    /// The same for one that uses AnTT.
    fn proof(kind: Kind, step: &str, of: &Planned, output: &str) -> Self {
        let mut draft = Draft::new(kind, step, of, output);
        draft.add(words(["--threads", THREADS]));
        draft
    }

    fn add(&mut self, words: Vec<String>) -> &mut Self {
        self.command.extend(words);
        self
    }

    /// Reads what an earlier step wrote, if there is one.
    fn reads(&mut self, step: Option<StepId>, path: String) -> &mut Self {
        if let Some(step) = step {
            self.inputs.insert(path, From::Step(step));
        }
        self
    }

    /// Reads our files, which the sandbox has in this folder.
    fn sees(&mut self, at: &str, files: Vec<(String, Digest)>) -> &mut Self {
        let files = files.into_iter();
        self.inputs
            .extend(files.map(|(path, digest)| (format!("{at}/{path}"), From::File(digest))));
        self
    }

    fn named(&mut self, of: &Planned, library: &[&str]) -> &mut Self {
        self.add(words(["--crate-name", &of.name]));
        if !library.is_empty() {
            self.add(vec!["--library-crates".to_owned(), library.join(",")]);
        }
        if of.role == Role::Tested {
            self.add(words(["--tests"]));
        }
        self
    }

    fn logic(&mut self, name: &str, libraries: &[String]) -> &mut Self {
        self.add(vec![
            "--checked-logic".to_owned(),
            format!("/stdlib/checked_{name}"),
        ]);
        self.add(vec![
            "--logic-hashes".to_owned(),
            format!("/stdlib/{name}.hashes"),
        ]);
        let libraries = libraries.iter();
        self.add(each(
            "--logic",
            libraries.map(|it| format!("{it}=/stdlib/logic/{it}/src")),
        ))
    }

    fn done(self, outputs: Vec<String>) -> Step {
        Step {
            kind: self.kind,
            crate_name: self.crate_name,
            command: self.command,
            inputs: self.inputs,
            outputs,
            has_checkout: false,
            kept: None,
        }
    }
}

impl Plan {
    /// A plan with no steps.
    pub fn new() -> Self {
        Plan::default()
    }

    /// All steps, each after those that it needs.
    pub fn steps(&self) -> impl Iterator<Item = (StepId, &Step)> {
        self.steps
            .iter()
            .enumerate()
            .map(|(index, it)| (StepId(index), it))
    }

    /// One step.
    pub fn step(&self, id: StepId) -> Option<&Step> {
        self.steps.get(id.0)
    }

    /// What the steps show.
    pub fn aims(&self) -> &[Aim] {
        &self.aims
    }

    /// What outlives the run.
    pub fn exports(&self) -> &[Export] {
        &self.exports
    }

    /// The same plan with another step in this place, to see that a plan which is wrong shows nothing.
    pub fn replaced(&self, id: StepId, step: Step) -> Self {
        let mut plan = self.clone();
        plan.libraries.clear();
        if let Some(it) = plan.steps.get_mut(id.0) {
            plan.index.remove(it);
            plan.index.insert(step.clone(), id);
            *it = step;
        }
        plan
    }

    fn push(&mut self, step: Step) -> StepId {
        if let Some(id) = self.index.get(&step) {
            return *id;
        }
        let id = StepId(self.steps.len());
        self.index.insert(step.clone(), id);
        self.steps.push(step);
        id
    }

    fn aim(&mut self, folder: &str, claim: Claim, needs: Vec<StepId>) {
        let is_same = |it: &Aim| it.folder == folder && it.claim == claim && it.needs == needs;
        self.newest = match self.aims.iter().position(is_same) {
            Some(index) => index,
            None => {
                self.aims.push(Aim {
                    folder: folder.to_owned(),
                    claim,
                    needs,
                });
                self.aims.len().saturating_sub(1)
            }
        };
    }

    /// The last aim that `add` asked for, which may be one that was there.
    pub fn newest(&self) -> usize {
        self.newest
    }

    fn export(&mut self, name: String, step: StepId, path: String) {
        let export = Export { name, step, path };
        if !self.exports.contains(&export) {
            self.exports.push(export);
        }
    }

    /// Adds what this mode takes for these crates, each after those that it uses. The last one can use all others.
    pub fn add(
        &mut self,
        crates: &[Crate],
        mode: &Mode,
        logic: &Logic,
        tools: &Tools,
        printing: Option<&Printing>,
    ) -> Result<(), Error> {
        let folders: Vec<_> = crates.iter().map(|it| it.folder.clone()).collect();
        let name = folders.last().map_or("", |it| manifest::name_of(it));
        manifest::check_chain(name, &folders)?;
        let last_at = crates.len().saturating_sub(1);
        let crates = crates.iter().enumerate();
        let crates: Vec<_> = crates
            .map(
                |(index, it)| match index == last_at && *mode != Mode::Tests {
                    true => it.clone(),
                    false => it.library(),
                },
            )
            .collect();
        let Some((last, libraries)) = crates.split_last() else {
            return Ok(());
        };
        for (index, it) in crates.iter().enumerate() {
            if !it.has("src/lib.rt") && !it.has("src/main.rt") {
                return Err(Error::NoRoot(it.folder.clone()));
            }
            let mut before = crates.iter().take(index);
            if let Some(dep) = it
                .below
                .iter()
                .find(|dep| !before.clone().any(|it| it.name() == **dep))
            {
                return Err(Error::NotBelow(it.folder.clone(), dep.clone()));
            }
            // What nothing uses would still have to hold, without anyone asking for it.
            if index.saturating_add(1) == crates.len()
                && let Some(other) =
                    before.find(|other| !it.below.iter().any(|dep| dep == other.name()))
            {
                return Err(Error::NotBelow(it.folder.clone(), other.name().to_owned()));
            }
        }
        // A crate with both roots is a library for those after it and for its tests, and a program by itself.
        if let Some(it) = libraries.iter().find(|it| !it.has("src/lib.rt")) {
            return Err(Error::ProgramBelow(it.folder.clone()));
        }
        match mode {
            Mode::Tests if !last.has("src/lib.rt") => {
                return Err(Error::NotALibrary(last.folder.clone()));
            }
            Mode::Unproved
            | Mode::Entry { .. }
            | Mode::Marks { .. }
            | Mode::Prove {
                executable: Some(_),
            } if !last.has("src/main.rt") => {
                return Err(Error::NotAProgram(last.folder.clone()));
            }
            Mode::Unproved => {
                self.build(&crates, last);
                return Ok(());
            }
            Mode::Entry { path } => {
                self.entry(&crates, last, path, tools);
                return Ok(());
            }
            Mode::Marks { functions } => {
                self.marks(&crates, last, *functions, tools);
                return Ok(());
            }
            Mode::Foreign => {
                self.foreign(&crates, last);
                return Ok(());
            }
            Mode::Bodies => {
                self.names(libraries, last);
                return Ok(());
            }
            Mode::Joined {
                image,
                axioms: None,
            } => {
                self.link(&crates, last, *image);
                return Ok(());
            }
            Mode::Joined { .. } | Mode::Linked(_) if !last.has("src/main.rt") => {
                return Err(Error::NotAProgram(last.folder.clone()));
            }
            _ => {}
        }

        let mut planned: Vec<Planned> = Vec::new();
        let is_trial = matches!(mode, Mode::Trial { .. });
        for it in libraries {
            let own = self.library(it, below(it, &planned), logic, is_trial);
            planned.push(own);
        }
        match mode {
            Mode::Trial { only } => self.trial(last, &planned, logic, only),
            Mode::Tests => {
                let mut own = self.plan(last, Role::Tested, &planned, logic, false);
                self.prove(last, &mut own, &planned, logic);
                self.test(last, own, planned, logic, tools);
            }
            Mode::Joined {
                image,
                axioms: Some(axioms),
            } => {
                let mut own = self.plan(last, Role::Program, &planned, logic, false);
                self.prove(last, &mut own, &planned, logic);
                let image = From::File(*image);
                let (joined, list) = self.join(&own, &planned, logic, image, FOREIGN_STACK, axioms);
                let mut proof = proof_of(&planned, &own);
                proof.push(joined);
                let claim = Claim::Conditional {
                    foreign: foreign_of(&planned, [&own]),
                    axioms: Some((joined, list)),
                };
                self.aim(&last.folder, claim, proof);
            }
            Mode::Linked(foreign) => {
                let mut own = self.plan(last, Role::Program, &planned, logic, false);
                self.prove(last, &mut own, &planned, logic);
                self.linked(&crates, last, &own, &planned, logic, foreign);
            }
            _ if last.has("src/main.rt") => {
                let mut own = self.plan(last, Role::Program, &planned, logic, false);
                self.prove(last, &mut own, &planned, logic);
                self.verdicts(&crates, last, own, &planned, logic, tools, mode, printing);
            }
            _ => {
                let own = self.library(last, planned.clone(), logic, false);
                self.aim(
                    &last.folder,
                    claim_of(&planned, &own),
                    proof_of(&planned, &own),
                );
            }
        }
        Ok(())
    }

    /// All steps of a library, and what they show unless it is only for a trial.
    fn library(
        &mut self,
        it: &Crate,
        below: Vec<Planned>,
        logic: &Logic,
        is_trial: bool,
    ) -> Planned {
        let is_same = |of: &&Library| {
            of.is_trial == is_trial && of.below == below && of.it == *it && of.logic == *logic
        };
        let known = self.libraries.get(&it.folder);
        if let Some(known) = known.and_then(|all| all.iter().find(is_same)) {
            return known.planned.clone();
        }
        let mut own = self.plan(it, Role::Library, &below, logic, is_trial);
        if !is_trial {
            self.prove(it, &mut own, &below, logic);
            self.aim(&it.folder, claim_of(&below, &own), proof_of(&below, &own));
        }
        let library = Library {
            it: it.clone(),
            below,
            logic: logic.clone(),
            is_trial,
            planned: own.clone(),
        };
        let same = self.libraries.entry(it.folder.clone());
        same.or_default().push(library);
        own
    }

    /// The first steps of a crate, which those after it need.
    fn plan(
        &mut self,
        it: &Crate,
        role: Role,
        below: &[Planned],
        logic: &Logic,
        is_trial: bool,
    ) -> Planned {
        let mut own = self.start(it, role, below);
        if !is_trial {
            self.bodies(it, &mut own, below);
        }
        if role != Role::Program {
            let contracts = own.file("contracts");
            let mut draft = Draft::proof(Kind::Contracts, "contracts", &own, &contracts);
            draft.named(&own, &library());
            common_words(&mut draft, below, logic);
            draft
                .add(each("--antt", specs(it)))
                .add(vec![root_of(it, role)])
                .sees(&at(it), it.below("src"));
            sees_specs(&mut draft, it);
            let beside = ["below", "layouts", "records"].map(|part| format!("{contracts}.{part}"));
            let outputs = [contracts].into_iter().chain(beside).collect();
            own.contracts = Some(self.push(draft.done(outputs)));
        }
        own
    }

    /// A crate with its interface.
    fn start(&mut self, it: &Crate, role: Role, below: &[Planned]) -> Planned {
        let stem = match role {
            Role::Tested => format!("{}-tests", it.name()),
            _ => it.name().to_owned(),
        };
        let mut own = Planned {
            name: it.name().to_owned(),
            stem,
            role,
            is_foreign: it.is_foreign,
            interface: None,
            bodies: None,
            contracts: None,
            theorem: None,
            typing: None,
        };

        let (interface, layouts) = (own.file("rti"), own.file("rtc"));
        let mut draft = Draft::new(Kind::Interface, "interface", &own, &interface);
        draft
            .named(&own, &[])
            .add(vec!["--codegen-output".to_owned(), layouts.clone()]);
        source_words(&mut draft, below);
        draft
            .add(vec![root_of(it, role)])
            .sees(&at(it), it.below("src"));
        own.interface = Some(self.push(draft.done(vec![interface, layouts])));
        own
    }

    /// Compiles its MIR.
    fn bodies(&mut self, it: &Crate, own: &mut Planned, below: &[Planned]) {
        let (bodies, exported) = (own.file("rtb"), own.file("rtg"));
        let mut draft = Draft::new(Kind::Bodies, "bodies", own, &bodies);
        draft
            .named(own, &[])
            .add(vec!["--export-output".to_owned(), exported.clone()]);
        source_words(&mut draft, below);
        draft
            .add(vec![root_of(it, own.role)])
            .sees(&at(it), it.below("src"));
        own.bodies = Some(self.push(draft.done(vec![bodies, exported])));
    }

    /// The steps that prove a crate, and that nothing after it waits for.
    fn prove(&mut self, it: &Crate, own: &mut Planned, below: &[Planned], logic: &Logic) {
        let root = root_of(it, own.role);
        let theorem = own.file("theorem");
        let mut draft = Draft::proof(Kind::Theorem, "theorem", own, &theorem);
        draft.named(own, &[]);
        common_words(&mut draft, below, logic);
        if own.role != Role::Program {
            let contracts = own.file("contracts");
            draft.add(vec!["--contracts".to_owned(), contracts.clone()]);
            draft.reads(own.contracts, contracts.clone());
            draft.reads(own.contracts, format!("{contracts}.below"));
            draft.reads(own.contracts, format!("{contracts}.records"));
        }
        draft.add(each("--antt", proofs(it)));
        if own.role == Role::Program {
            // Its theorem checks its contracts, and its verdict its types.
            draft.add(each("--spec", specs(it)));
            sees_specs(&mut draft, it);
        }
        draft.add(vec![root]);
        draft
            .sees(&at(it), it.below("src"))
            .sees(&at(it), it.below("proofs"));
        own.theorem = Some(self.push(draft.done(vec![theorem.clone()])));

        if own.role != Role::Program {
            let typing = own.file("typing");
            let mut draft = Draft::proof(Kind::Typing, "typing", own, &typing);
            draft.named(own, &[]).logic("logic", &logic.crates);
            let known = library().into_iter().map(|it| in_library(it, "contracts"));
            draft.add(each("--contracts", known));
            for it in below {
                let contracts = it.file("contracts");
                draft.add(vec!["--contracts".to_owned(), contracts.clone()]);
                draft.reads(it.contracts, contracts.clone());
                draft.reads(it.contracts, format!("{contracts}.layouts"));
            }
            draft.add(vec![theorem.clone()]).reads(own.theorem, theorem);
            own.typing = Some(self.push(draft.done(vec![typing])));
        }
    }

    /// Links the theorems of a program and of all below it.
    fn verdict(
        &mut self,
        own: &Planned,
        below: &[Planned],
        logic: &Logic,
        output: &str,
        options: Vec<String>,
        image: Option<From>,
    ) -> StepId {
        let mut draft = Draft::proof(Kind::Verdict, "verdict", own, output);
        draft
            .add(words(["--crate-name", &own.name]))
            .logic("linux_logic", &logic.linux)
            .add(options);
        draft.add(each(
            "--bodies",
            library().into_iter().map(|it| in_library(it, "rtb")),
        ));
        for it in below.iter().chain([own]) {
            draft
                .add(vec!["--bodies".to_owned(), it.file("rtb")])
                .reads(it.bodies, it.file("rtb"));
        }
        // It checks the types of what it takes from the standard library, and of the program.
        draft.add(
            library()
                .into_iter()
                .map(|it| in_library(it, "theorem"))
                .collect(),
        );
        for it in below {
            draft
                .add(vec![it.file("typing")])
                .reads(it.typing, it.file("typing"));
        }
        draft
            .add(vec![own.file("theorem")])
            .reads(own.theorem, own.file("theorem"));
        let mut outputs = vec![output.to_owned()];
        if let Some(image) = image {
            draft.inputs.insert(IMAGE.to_owned(), image);
            outputs.push(format!("{output}.axioms"));
        }
        self.push(draft.done(outputs))
    }

    /// Adds a program to its foreign code, with a verdict that takes these axioms. Returns where that lists them.
    fn join(
        &mut self,
        own: &Planned,
        below: &[Planned],
        logic: &Logic,
        image: From,
        stack: &str,
        axioms: &[String],
    ) -> (StepId, String) {
        let executable = format!("/proofs/{}", own.stem);
        let list = format!("{executable}.axioms");
        let mut options = words(["-O3", "--image", IMAGE, "--foreign-stack", stack]);
        options.extend(each("--axiom", axioms.iter().cloned()));
        let joined = self.verdict(own, below, logic, &executable, options, Some(image));
        self.export(own.stem.clone(), joined, executable);
        self.export(format!("{}.axioms", own.stem), joined, list.clone());
        (joined, list)
    }

    /// Links a program's foreign code, adds the program to that, and compares the axioms that this took with those that
    /// someone committed.
    fn linked(
        &mut self,
        crates: &[Crate],
        last: &Crate,
        own: &Planned,
        below: &[Planned],
        logic: &Logic,
        foreign: &Foreign,
    ) {
        let (mut needs, written) = self.imports(crates, last);
        let sources = foreign.sources.iter();
        let sources = sources.map(|(path, digest)| (path.clone(), From::File(*digest)));
        let written = written
            .into_iter()
            .map(|(_, step, path)| (path, From::Step(step)));
        let image = self.push(Step {
            kind: Kind::Image,
            crate_name: own.stem.clone(),
            command: vec![foreign.image.clone()],
            inputs: sources.chain(written).collect(),
            outputs: words([IMAGE]),
            has_checkout: false,
            kept: None,
        });
        // Which of their functions it takes is what the committed list says.
        let declaring = foreign_of(below, [own]);
        let stack = foreign.stack.to_string();
        let (joined, list) = self.join(own, below, logic, From::Step(image), &stack, &declaring);

        let committed = format!("{}/{}", at(last), foreign.axioms.0);
        let script = concat!(
            "if ! changes=$({ test -f \"$1\" && sed '/^    \\/\\/ Why: /d' \"$1\"; } | diff - \"$2\"); then ",
            "printf 'error: the verdict rests on other axioms than this file has. Read each that is new, say why it holds, ",
            "and test it\\n --> %s:1:1\\n%s\\n' \"$1\" \"$changes\" >&2; exit 1; fi"
        );
        let mut command = words(["bash", "-euo", "pipefail", "-c", script, "axioms"]);
        command.extend([committed.clone(), list.clone()]);
        let compared = self.push(Step {
            kind: Kind::Axioms,
            crate_name: own.stem.clone(),
            command,
            inputs: foreign
                .axioms
                .1
                .map(|it| (committed, From::File(it)))
                .into_iter()
                .chain([(list.clone(), From::Step(joined))])
                .collect(),
            outputs: Vec::new(),
            has_checkout: false,
            kept: None,
        });
        // First what is edited, so that a status names that.
        let mut proof = proof_of(below, own);
        proof.append(&mut needs);
        proof.extend([image, joined, compared]);
        let claim = Claim::Conditional {
            foreign: declaring,
            axioms: Some((joined, list)),
        };
        self.aim(&last.folder, claim, proof);
    }

    /// Compiles the MIR of all crates, whose last may be a program.
    fn compiled(&mut self, crates: &[Crate], last: &Crate) -> Vec<Planned> {
        let mut planned: Vec<Planned> = Vec::new();
        for it in crates {
            let is_program = it.folder == last.folder && it.has("src/main.rt");
            let role = if is_program {
                Role::Program
            } else {
                Role::Library
            };
            let used = below(it, &planned);
            let mut own = self.start(it, role, &used);
            self.bodies(it, &mut own, &used);
            planned.push(own);
        }
        planned
    }

    /// Compiles all crates into one object, whose last may be a library with exports, and proves nothing.
    fn object(&mut self, crates: &[Crate], last: &Crate) -> (Vec<Planned>, StepId, String) {
        let planned = self.compiled(crates, last);
        let object = format!("/proofs/{}.o", last.name());
        let mut command = words([RATTLE, "object", "--output", &object]);
        command.extend(words(["--crate-name", last.name()]));
        command.extend(words(["--library-crates", &library().join(",")]));
        command.extend(words(["-O3", "--whole-program"]));
        let mut inputs = BTreeMap::new();
        // The crate that the object is of comes first.
        let own = planned.iter().rev().take(1);
        for it in own.chain(planned.iter().take(planned.len().saturating_sub(1))) {
            command.push(it.file("rtb"));
            inputs.extend(it.bodies.map(|step| (it.file("rtb"), From::Step(step))));
        }
        command.extend(library().into_iter().map(|it| in_library(it, "rtb")));
        let step = self.push(Step {
            kind: Kind::Object,
            crate_name: last.name().to_owned(),
            command,
            inputs,
            outputs: vec![object.clone()],
            has_checkout: false,
            kept: None,
        });
        (planned, step, object)
    }

    /// Prints the MIR of a function and of all that it calls, with no proof.
    fn entry(&mut self, crates: &[Crate], last: &Crate, path: &str, tools: &Tools) {
        let planned = self.compiled(crates, last);
        let join = self.join_tool(tools);
        let mirtext = self.tool("mirtext", tools);
        let printed = format!("/proofs/{}.entry.json", last.name());
        let script = format!(
            "/proofs/join /tmp/whole \"$1\" \"${{@:3}}\" && /proofs/mirtext program /tmp/whole \"$2\" >{printed}"
        );
        let mut command = words(["bash", "-euo", "pipefail", "-c", &script, "entry"]);
        command.extend(words([last.name(), path]));
        command.extend(library().into_iter().map(|it| in_library(it, "rtb")));
        let mut draft = Draft {
            kind: Kind::Entry,
            crate_name: last.name().to_owned(),
            command,
            inputs: BTreeMap::new(),
        };
        draft
            .reads(Some(join), "/proofs/join".to_owned())
            .reads(Some(mirtext), "/proofs/mirtext".to_owned());
        for it in &planned {
            draft
                .add(vec![it.file("rtb")])
                .reads(it.bodies, it.file("rtb"));
        }
        let step = self.push(draft.done(vec![printed]));
        self.aim(&last.folder, Claim::Unproved, vec![step]);
    }

    /// Prints the MIR of these functions, with marks, and the line of each mark.
    fn marks(&mut self, crates: &[Crate], last: &Crate, functions: Digest, tools: &Tools) {
        let script = "cd /rattle/rattle && exec python3 -I /ours/lines/make.py";
        let lines = self.tool_from("lines", script, tools.marking.iter());
        let mirtext = self.tool("mirtext", tools);
        let [marked, places] =
            ["marked.json", "lines"].map(|it| format!("/proofs/{}.{it}", last.name()));
        let script = format!(
            "/proofs/lines /tmp/marked {places} \"$@\" && mapfile -t functions </functions \
             && /proofs/mirtext program /tmp/marked \"${{functions[@]}}\" >{marked}"
        );
        let mut draft = Draft {
            kind: Kind::Marks,
            crate_name: last.name().to_owned(),
            command: words(["bash", "-euo", "pipefail", "-c", &script, "marks"]),
            inputs: [("/functions".to_owned(), From::File(functions))].into(),
        };
        draft
            .reads(Some(lines), "/proofs/lines".to_owned())
            .reads(Some(mirtext), "/proofs/mirtext".to_owned());
        for name in library() {
            let root = format!("/rattle/rattle/library/{name}/src/lib.rt");
            draft.add(words([name, &root]));
        }
        for it in crates {
            let role = if it.folder == last.folder {
                Role::Program
            } else {
                Role::Library
            };
            draft
                .add(words([it.name(), &root_of(it, role)]))
                .sees(&at(it), it.below("src"));
        }
        let mut step = draft.done(vec![marked, places]);
        step.has_checkout = true;
        let step = self.push(step);
        self.aim(&last.folder, Claim::Unproved, vec![step]);
    }

    /// Counts the instructions of one program, for each of its entries, with this Valgrind.
    pub fn count(&mut self, it: &Programs, valgrind: &str) -> StepId {
        let entries = it.cases.len().to_string();
        let command = ["bash", "-c", bench::COUNT, "count", valgrind, &entries];
        self.measure(it, Kind::Count, words(command))
    }

    /// Times these programs in turns, for each of their entries.
    pub fn time(&mut self, it: &Programs) -> StepId {
        let (programs, entries) = (it.programs.len().to_string(), it.cases.len().to_string());
        let mut command = words(["python3", "-Ic", bench::TIME, &programs, &entries]);
        command.extend(it.lacks.iter().map(usize::to_string));
        self.measure(it, Kind::Time, command)
    }

    fn measure(&mut self, it: &Programs, kind: Kind, command: Vec<String>) -> StepId {
        let programs = it.programs.iter().enumerate();
        let programs = programs.map(|(index, it)| (format!("/programs/{index}"), From::File(*it)));
        let cases = it.cases.iter().enumerate();
        let cases = cases.map(|(entry, it)| (format!("/cases/{entry}.txt"), From::File(*it)));
        self.push(Step {
            kind,
            crate_name: it.crate_name.clone(),
            command,
            inputs: programs.chain(cases).collect(),
            outputs: words([MEASURED]),
            has_checkout: false,
            kept: None,
        })
    }

    /// Writes what the foreign code is linked with, for a link by hand.
    fn foreign(&mut self, crates: &[Crate], last: &Crate) {
        let (needs, written) = self.imports(crates, last);
        for (name, step, path) in written {
            self.export(format!("{}.foreign/{name}", last.name()), step, path);
        }
        self.aim(&last.folder, Claim::Unproved, needs);
    }

    /// The steps that write the names that the crates import, and the Rust that calls Rust. Returns them, and each file by its
    /// name with its step and its path there.
    fn imports(
        &mut self,
        crates: &[Crate],
        last: &Crate,
    ) -> (Vec<StepId>, Vec<(String, StepId, String)>) {
        let (planned, compiled, object) = self.object(crates, last);
        let imports = "/proofs/imports.o".to_owned();
        let command = words([RATTLE, "imports", "--output", &imports]);
        let named = words(["--crate-name", last.name(), &object]);
        let listed = self.push(Step {
            kind: Kind::Imports,
            crate_name: last.name().to_owned(),
            command: command.into_iter().chain(named).collect(),
            inputs: [(object, From::Step(compiled))].into(),
            outputs: vec![imports.clone()],
            has_checkout: false,
            kept: None,
        });
        let mut written = vec![("imports.o".to_owned(), listed, imports)];
        let mut needs = vec![compiled, listed];
        for (it, own) in crates.iter().zip(&planned).filter(|it| it.0.is_foreign) {
            let shims = own.file("rs");
            let mut draft = Draft::new(Kind::Shims, "shims", own, &shims);
            draft.named(own, &[]);
            source_words(&mut draft, &below(it, &planned));
            draft
                .add(vec![root_of(it, own.role)])
                .sees(&at(it), it.below("src"));
            let step = self.push(draft.done(vec![shims.clone()]));
            written.push((format!("{}.rs", own.name), step, shims));
            needs.push(step);
        }
        (needs, written)
    }

    /// Adds what is compiled to its foreign code, with no proof.
    fn link(&mut self, crates: &[Crate], last: &Crate, image: Digest) {
        let (_, compiled, object) = self.object(crates, last);
        let stem = format!("{}-unproved", last.name());
        let output = format!("/proofs/{stem}");
        let mut command = words([RATTLE, "link", "--output", &output, "--unproved"]);
        command.extend(words(["--crate-name", last.name(), "--image", IMAGE]));
        command.extend(words(["--foreign-stack", FOREIGN_STACK, &object]));
        let step = self.push(Step {
            kind: Kind::Link,
            crate_name: last.name().to_owned(),
            command,
            inputs: [
                (object, From::Step(compiled)),
                (IMAGE.to_owned(), From::File(image)),
            ]
            .into(),
            outputs: vec![output.clone()],
            has_checkout: false,
            kept: None,
        });
        self.export(stem, step, output);
        self.aim(&last.folder, Claim::Unproved, vec![compiled, step]);
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "one caller, which has them all by these names"
    )]
    fn verdicts(
        &mut self,
        crates: &[Crate],
        last: &Crate,
        own: Planned,
        below: &[Planned],
        logic: &Logic,
        tools: &Tools,
        mode: &Mode,
        printing: Option<&Printing>,
    ) {
        let mut proof = proof_of(below, &own);
        let path = own.file("mir");
        let mir = self.verdict(&own, below, logic, &path, words(["--mir"]), None);
        proof.push(mir);
        self.export(format!("{}.mir", own.stem), mir, path.clone());
        let level = match mode {
            Mode::Prove { executable } => *executable,
            _ => None,
        };
        let executable = format!("/proofs/{}", own.stem);
        let compiled = (level.is_some() || printing.is_some()).then(|| {
            let options = match level {
                Some(Level::O3) => words(["-O3", "--whole-program"]),
                _ => Vec::new(),
            };
            let compiled = self.verdict(&own, below, logic, &executable, options, None);
            self.export(own.stem.clone(), compiled, executable.clone());
            compiled
        });
        proof.extend(compiled.filter(|_| level.is_some()));
        let claim = Claim::Proven {
            mir: Some((mir, path.clone())),
        };
        self.aim(&last.folder, claim, proof.clone());
        let Some(printing) = printing else {
            return;
        };

        let expansion = own.file("expansion");
        let mut draft = Draft::new(Kind::Expand, "expand", &own, &expansion);
        draft.named(&own, &[]);
        source_words(&mut draft, below);
        draft
            .add(vec![root_of(last, Role::Program)])
            .sees(&at(last), last.below("src"));
        let expanded = self.push(draft.done(vec![expansion.clone()]));

        let mirtext = self.tool("mirtext", tools);
        let printed = own.file("printed");
        let wanted = &printing.wanted;
        let slices: Vec<_> = wanted
            .ran()
            .map(|(it, name)| (it, name, own.file(&format!("{}.slice", answers::short(it)))))
            .collect();
        // `print.sh` names each crate by its folder in rattle/.
        let folders: Vec<_> = crates
            .iter()
            .map(|it| it.folder.trim_start_matches("rattle/"))
            .collect();
        let libraries = folders
            .split_last()
            .map_or(String::new(), |it| it.1.join(" "));
        let script = format!("bash /ours/print.sh \"$@\" >{printed}");
        let mut command = words(["bash", "-euo", "pipefail", "-c", &script, "print"]);
        command.push(folders.last().map_or(String::new(), ToString::to_string));
        command.push(libraries);
        command
            .extend([&wanted.exports, &wanted.shown, &wanted.interpreted].map(|it| it.join(" ")));
        command.push(wanted.calls.clone().unwrap_or_default());
        let mut draft = Draft {
            kind: Kind::Print,
            crate_name: own.stem.clone(),
            command,
            inputs: BTreeMap::new(),
        };
        for (it, folder) in crates.iter().zip(&folders) {
            draft.sees(&format!("/ours/{folder}"), it.below("src"));
        }
        let script = |path: &str| {
            let found = tools.printing.get_key_value(path);
            found.map(|(path, digest)| (path.clone(), From::File(*digest)))
        };
        draft.inputs.extend(script("/ours/print.sh"));
        draft
            .reads(Some(mir), path)
            .reads(compiled, executable)
            .reads(own.interface, own.file("rti"))
            .reads(Some(expanded), expansion)
            .reads(Some(mirtext), "/proofs/mirtext".to_owned());
        // `mirtext` says what the public types of those are too.
        for it in below {
            draft.reads(it.interface, it.file("rti"));
        }
        let outputs = slices.iter().map(|it| it.2.clone());
        let print = self.push(draft.done([printed.clone()].into_iter().chain(outputs).collect()));

        // It sees nothing else of the program, so an edit that a function doesn't reach leaves its answers as they were.
        let interpret = self.tool("interpret", tools);
        let mut ran = Vec::new();
        for (function, name, slice) in slices {
            let output = own.file(&name);
            // One that makes its own calls has none.
            let own_cases = printing.cases.get(function);
            let cases = own_cases.map_or("", |_| " /proofs/cases.txt");
            let run = format!("bash /ours/interpret.sh \"$@\"{cases} >{output}");
            let mut draft = Draft {
                kind: Kind::Answers,
                crate_name: format!("{}.{}", own.stem, answers::short(function)),
                command: words(["bash", "-euo", "pipefail", "-c", &run, "interpret"]),
                inputs: BTreeMap::new(),
            };
            draft.command.extend([slice.clone(), function.clone()]);
            draft.inputs.extend(script("/ours/interpret.sh"));
            // Only its own, so that a new one for another function leaves its answers as they were.
            let own_cases = own_cases.map(|it| ("/proofs/cases.txt".to_owned(), From::File(*it)));
            draft.inputs.extend(own_cases);
            draft
                .reads(Some(print), slice)
                .reads(Some(interpret), "/proofs/interpret".to_owned());
            ran.push((self.push(draft.done(vec![output.clone()])), output));
        }
        let needs = proof
            .into_iter()
            .chain(compiled)
            .chain([expanded, mirtext, print, interpret])
            .chain(ran.iter().map(|it| it.0))
            .collect();
        self.aim(
            &last.folder,
            Claim::Answered {
                printed: (print, printed),
                ran,
            },
            needs,
        );
    }

    /// Compiles rattle/mirtext or rattle/interpret, which no proof covers.
    fn tool(&mut self, name: &str, tools: &Tools) -> StepId {
        let script = format!("cd /rattle/rattle && exec python3 -I /ours/steps.py {name}");
        let folder = format!("/ours/{name}/");
        let files = tools.printing.iter();
        let files = files.filter(|it| it.0 == "/ours/steps.py" || it.0.starts_with(&folder));
        self.tool_from(name, &script, files)
    }

    /// Compiles rattle/corpus/join, which no proof covers either.
    fn join_tool(&mut self, tools: &Tools) -> StepId {
        // `steps.py corpus` makes Rattle's generator of random programs too, which nothing here needs.
        let script = "cd /rattle/rattle && exec python3 -Ic 'import sys; sys.path.insert(0, \"/ours\"); import steps; \
            steps.make_on_compiler(\"join\", \"/ours/corpus/join/src/main.rt\")'";
        self.tool_from("join", script, tools.joining.iter())
    }

    fn tool_from<'a>(
        &mut self,
        name: &str,
        script: &str,
        files: impl Iterator<Item = (&'a String, &'a Digest)>,
    ) -> StepId {
        self.push(Step {
            kind: Kind::Build,
            crate_name: name.to_owned(),
            command: words(["bash", "-euc", script]),
            inputs: files
                .map(|(path, digest)| (path.clone(), From::File(*digest)))
                .collect(),
            outputs: vec![format!("/proofs/{name}")],
            has_checkout: true,
            kept: None,
        })
    }

    /// Proves Rattle's own program that runs one of the crate's tests, and runs each.
    fn test(
        &mut self,
        last: &Crate,
        own: Planned,
        mut below: Vec<Planned>,
        logic: &Logic,
        tools: &Tools,
    ) {
        let mut proof = proof_of(&below, &own);
        let mut draft = Draft::new(Kind::TestList, "test-list", &own, &own.file("test-list"));
        draft.named(&own, &[]);
        source_words(&mut draft, &below);
        draft
            .add(vec![root_of(last, Role::Tested)])
            .sees(&at(last), last.below("src"));
        let listed = self.push(draft.done(vec![own.file("test-list")]));

        let harness = Crate {
            folder: format!("{}_harness", last.name()),
            files: tools
                .harness
                .iter()
                .filter(|it| it.0.starts_with("src/"))
                .map(|(path, digest)| (path.clone(), *digest))
                .collect(),
            below: below
                .iter()
                .chain([&own])
                .map(|it| it.name.clone())
                .collect(),
            is_foreign: false,
            of_program: BTreeSet::new(),
        };
        let (stem, list) = (own.stem.clone(), own.file("test-list"));
        below.push(own);
        let mut runner = self.plan(&harness, Role::Program, &below, logic, false);
        self.prove(&harness, &mut runner, &below, logic);
        proof.extend(runner.proof());
        let executable = format!("/proofs/{}", runner.stem);
        let compiled = self.verdict(&runner, &below, logic, &executable, Vec::new(), None);

        // The second program is for tests with `io` clauses, which we don't support. An empty one fails them.
        let report = format!("/proofs/{stem}.report");
        let script = format!(
            "touch /tmp/none; bash /tests/run_tests.sh {executable} /tmp/none {list} | tee {report}"
        );
        let command = words(["bash", "-euo", "pipefail", "-c", &script]);
        let mut draft = Draft {
            kind: Kind::Test,
            crate_name: last.name().to_owned(),
            command,
            inputs: BTreeMap::new(),
        };
        let script = tools.harness.get("run_tests.sh");
        draft
            .inputs
            .extend(script.map(|it| ("/tests/run_tests.sh".to_owned(), From::File(*it))));
        draft
            .reads(Some(compiled), executable)
            .reads(Some(listed), list);
        let ran = self.push(draft.done(vec![report.clone()]));
        proof.extend([compiled, listed, ran]);
        self.aim(
            &last.folder,
            Claim::Tested {
                report: (ran, report),
            },
            proof,
        );
    }

    /// Reports what is unproved, starting from AnTT's cache of the last trial.
    fn trial(&mut self, last: &Crate, below: &[Planned], logic: &Logic, only: &[String]) {
        let role = if last.has("src/main.rt") {
            Role::Program
        } else {
            Role::Library
        };
        let own = Planned {
            name: last.name().to_owned(),
            stem: last.name().to_owned(),
            role,
            is_foreign: last.is_foreign,
            interface: None,
            bodies: None,
            contracts: None,
            theorem: None,
            typing: None,
        };
        let output = own.file("trial");
        let mut draft = Draft::proof(Kind::Trial, "theorem", &own, &output);
        draft.add(words(["--trial"]));
        if !only.is_empty() {
            draft
                .add(each("--only", only.iter().cloned()))
                .add(words(["--no-callees"]));
        }
        draft.named(&own, &[]);
        common_words(&mut draft, below, logic);
        draft.add(each(
            "--records",
            library()
                .into_iter()
                .map(|it| in_library(it, "contracts.records")),
        ));
        for it in below {
            let records = it.file("contracts.records");
            draft
                .add(vec!["--records".to_owned(), records.clone()])
                .reads(it.contracts, records);
        }
        draft
            .add(each("--spec", specs(last)))
            .add(each("--antt", proofs(last)))
            .add(vec![root_of(last, role)]);
        for part in ["src", "proofs"] {
            draft.sees(&at(last), last.below(part));
        }
        sees_specs(&mut draft, last);
        let mut step = draft.done(Vec::new());
        step.kept = Some(format!("{output}.cache"));
        let trial = self.push(step);
        let needs = below
            .iter()
            .flat_map(|it| [it.interface, it.contracts])
            .flatten()
            .chain([trial])
            .collect();
        self.aim(
            &last.folder,
            Claim::Trial {
                only: only.to_vec(),
            },
            needs,
        );
    }

    /// Compiles just the MIR of a crate.
    fn names(&mut self, libraries: &[Crate], last: &Crate) {
        let mut planned = Vec::new();
        for it in libraries {
            let own = self.start(it, Role::Library, &below(it, &planned));
            planned.push(own);
        }
        let role = if last.has("src/main.rt") {
            Role::Program
        } else {
            Role::Library
        };
        let mut own = self.start(last, role, &planned);
        self.bodies(last, &mut own, &planned);
        self.aim(
            &last.folder,
            Claim::Unproved,
            own.bodies.into_iter().collect(),
        );
    }

    /// Compiles a program with no proof.
    fn build(&mut self, crates: &[Crate], last: &Crate) {
        let stem = format!("{}-unproved", last.name());
        let output = format!("/proofs/{stem}");
        let library = LIBRARY.map(|it| it.0).join(",");
        let mut command = words([RATTLE, "build", "--output", &output, "--unproved", "-O3"]);
        command.extend(words([
            "--crate-name",
            last.name(),
            "--library-crates",
            &library,
        ]));
        for (name, deps) in LIBRARY {
            let words: Vec<_> = [format!("{name}={}", in_library(name, "rti"))]
                .into_iter()
                .chain(deps.iter().map(ToString::to_string))
                .collect();
            command.push(words.join(","));
        }
        let mut inputs = BTreeMap::new();
        for it in crates {
            let is_last = it.folder == last.folder;
            let root = root_of(
                it,
                if is_last {
                    Role::Program
                } else {
                    Role::Library
                },
            );
            let known = ["core", "std"]
                .into_iter()
                .chain(it.below.iter().map(String::as_str));
            let known: Vec<_> = known.collect();
            command.push(format!("{}={root},{}", it.name(), known.join(",")));
            inputs.extend(
                it.below("src")
                    .into_iter()
                    .map(|(path, digest)| (format!("{}/{path}", at(it)), From::File(digest))),
            );
        }
        let step = self.push(Step {
            kind: Kind::Build,
            crate_name: last.name().to_owned(),
            command,
            inputs,
            outputs: vec![output.clone()],
            has_checkout: false,
            kept: None,
        });
        self.export(stem, step, output);
        self.aim(&last.folder, Claim::Unproved, vec![step]);
    }
}

/// All that has to pass for a crate to be proven.
fn proof_of(below: &[Planned], own: &Planned) -> Vec<StepId> {
    below.iter().chain([own]).flat_map(Planned::proof).collect()
}

fn at(it: &Crate) -> String {
    format!("/crates/{}", it.name())
}

fn root_of(it: &Crate, role: Role) -> String {
    let root = if role == Role::Program { "main" } else { "lib" };
    format!("{}/src/{root}.rt", at(it))
}

/// The crates that Rattle resolves names in, and those whose layouts it needs.
fn source_words(draft: &mut Draft, below: &[Planned]) {
    for (option, extension) in [("--interface", "rti"), ("--codegen-interface", "rtc")] {
        draft.add(each(
            option,
            ["core", "std"].map(|it| in_library(it, extension)),
        ));
        for it in below {
            draft
                .add(vec![option.to_owned(), it.file(extension)])
                .reads(it.interface, it.file(extension));
        }
    }
}

/// What the contracts and the theorem of a crate both take.
fn common_words(draft: &mut Draft, below: &[Planned], logic: &Logic) {
    draft.logic("logic", &logic.crates);
    source_words(draft, below);
    draft.add(each(
        "--contracts",
        library().into_iter().map(|it| in_library(it, "contracts")),
    ));
    for it in below {
        let contracts = it.file("contracts");
        draft.add(vec!["--contracts".to_owned(), contracts.clone()]);
        draft.reads(it.contracts, contracts.clone());
        draft.reads(it.contracts, format!("{contracts}.below"));
    }
    // Rattle needn't track what it reads, since the key of a step has all of it.
    draft.add(words(["--untracked"]));
}

fn antt(it: &Crate, folder: &str) -> Vec<String> {
    let files = it.below(folder).into_iter().map(|it| it.0);
    files.filter(|it| it.ends_with(".antt")).collect()
}

/// These proofs give the members of impls, so contracts read them.
fn is_impls(path: &str) -> bool {
    path == "proofs/Impls.antt" || path.starts_with("proofs/Impls/")
}

/// A file's path in this folder, which may have another of that name.
fn inside<'a>(folder: &str, path: &'a str) -> &'a str {
    let rest = path
        .strip_prefix(folder)
        .and_then(|it| it.strip_prefix('/'));
    rest.unwrap_or(path)
}

/// What states the contracts, by the names that Rattle's rules give it.
fn specs(it: &Crate) -> Vec<String> {
    let named = |name: &str, path: &str| format!("{name}={}/{path}", at(it));
    let specs = antt(it, "specs").into_iter();
    let specs = specs.map(|path| named(inside("specs", &path), &path));
    let lemmas = antt(it, "lemmas").into_iter();
    let lemmas = lemmas.map(|path| named(&format!("Lemmas/{}", inside("lemmas", &path)), &path));
    let impls = antt(it, "proofs").into_iter().filter(|it| is_impls(it));
    let impls = impls.map(|path| named(&format!("../{path}"), &path));
    specs.chain(lemmas).chain(impls).collect()
}

fn sees_specs(draft: &mut Draft, it: &Crate) {
    draft
        .sees(&at(it), it.below("specs"))
        .sees(&at(it), it.below("lemmas"));
    let impls = it.below("proofs").into_iter().filter(|it| is_impls(&it.0));
    draft.sees(&at(it), impls.collect());
}

fn proofs(it: &Crate) -> Vec<String> {
    let files = antt(it, "proofs").into_iter();
    files
        .map(|path| format!("{}={}/{path}", inside("proofs", &path), at(it)))
        .collect()
}
