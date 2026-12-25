//! What both are asked, as `rattle/snek_maker/src/replay.rt` reads it, and what `snek` answers, as that writes it.

use crate::plan::{
    self, Aim, Claim, Crate, From, Kind, Level, Logic, Mode, Plan, Printing, StepId, Tools,
};
use crate::session::{Ended, Found, Order, Policy, Session, Toolchain};
use snek::Digest;
use snek::manifest::{self, Manifest};
use std::collections::BTreeMap;

/// Some crates to plan a mode for.
#[derive(Clone)]
pub struct Added {
    pub crates: Vec<Crate>,
    /// Whether they say themselves which others they use, whatever the manifest says of that.
    pub has_own: bool,
    pub mode: Mode,
    pub printing: Option<Printing>,
}

/// All that one run of the replay reads.
#[derive(Clone)]
pub struct World {
    pub logic: Logic,
    pub tools: Tools,
    /// The `snek.toml` at the root.
    pub root: String,
    /// Each folder in rattle/ with its own.
    pub entries: BTreeMap<String, String>,
    /// Whether to ask what each of those needs too.
    pub is_asked: bool,
    pub added: Vec<Added>,
}

/// In the order of `Kind`, without those that only `snek bench` has.
const KINDS: [Kind; 21] = [
    Kind::Interface,
    Kind::Bodies,
    Kind::Contracts,
    Kind::Theorem,
    Kind::Typing,
    Kind::Verdict,
    Kind::Trial,
    Kind::Build,
    Kind::TestList,
    Kind::Test,
    Kind::Expand,
    Kind::Print,
    Kind::Answers,
    Kind::Object,
    Kind::Imports,
    Kind::Shims,
    Kind::Link,
    Kind::Entry,
    Kind::Marks,
    Kind::Image,
    Kind::Axioms,
];

#[derive(Default)]
struct Question(Vec<u8>);

impl Question {
    fn number(&mut self, it: usize) {
        let it = u16::try_from(it).expect("a question has numbers of 16 bits");
        self.0.extend(it.to_le_bytes());
    }

    fn text(&mut self, it: &str) {
        self.number(it.len());
        self.0.extend(it.as_bytes());
    }

    fn texts(&mut self, them: &[String]) {
        self.number(them.len());
        them.iter().for_each(|it| self.text(it));
    }

    fn flag(&mut self, it: bool) {
        self.0.push(it.into());
    }

    fn digest(&mut self, it: Digest) {
        self.0.extend(it.as_bytes());
    }

    /// In no order that anyone relies on, since the Rattle has to find its own.
    fn files(&mut self, files: &BTreeMap<String, Digest>, of_program: impl Fn(&String) -> bool) {
        self.number(files.len());
        let mut files: Vec<_> = files.iter().collect();
        files.sort_by_key(|it| (it.1, it.0));
        for (path, digest) in files {
            self.text(path);
            self.digest(*digest);
            self.flag(of_program(path));
        }
    }

    fn mode(&mut self, mode: &Mode) {
        let tag = match mode {
            Mode::Prove { executable: None } => 0,
            Mode::Prove {
                executable: Some(Level::Default),
            } => 1,
            Mode::Prove { .. } => 2,
            Mode::Tests => 3,
            Mode::Unproved => 4,
            Mode::Entry { .. } => 5,
            Mode::Marks { .. } => 6,
            Mode::Foreign => 7,
            Mode::Linked(_) => 8,
            Mode::Joined { axioms: None, .. } => 9,
            Mode::Joined { .. } => 10,
            Mode::Trial { .. } => 11,
            _ => panic!("a new mode"),
        };
        self.0.push(tag);
        match mode {
            Mode::Entry { path } => self.text(path),
            Mode::Marks { functions } => self.digest(*functions),
            Mode::Linked(it) => {
                self.text(&it.image);
                self.files(&it.sources, |_| false);
                self.text(&it.axioms.0);
                self.flag(it.axioms.1.is_some());
                it.axioms.1.iter().for_each(|it| self.digest(*it));
                assert_eq!(it.stack % 4096, 0);
                self.number((it.stack / 4096) as usize);
            }
            Mode::Joined { image, axioms } => {
                self.digest(*image);
                axioms.iter().for_each(|it| self.texts(it));
            }
            Mode::Trial { only } => self.texts(only),
            _ => {}
        }
    }

    fn added(&mut self, it: &Added) {
        self.0.push(0);
        self.number(it.crates.len());
        for one in &it.crates {
            self.text(&one.folder);
            self.files(&one.files, |it| one.of_program.contains(it));
            self.flag(one.is_foreign);
        }
        self.flag(it.has_own);
        if it.has_own {
            it.crates.iter().for_each(|it| self.texts(&it.below));
        }
        self.mode(&it.mode);
        self.flag(it.printing.is_some());
        if let Some(it) = &it.printing {
            let wanted = &it.wanted;
            self.texts(&wanted.shown);
            self.texts(&wanted.exports);
            self.texts(&wanted.interpreted);
            self.flag(wanted.calls.is_some());
            wanted.calls.iter().for_each(|it| self.text(it));
            self.digest(it.cases);
        }
    }
}

#[derive(Default)]
struct Answer(Vec<u8>);

impl Answer {
    fn number(&mut self, it: usize) {
        self.0.extend((it as u64).to_le_bytes());
    }

    fn text(&mut self, it: &str) {
        self.number(it.len());
        self.0.extend(it.as_bytes());
    }

    fn texts(&mut self, them: &[String]) {
        self.number(them.len());
        them.iter().for_each(|it| self.text(it));
    }

    fn flag(&mut self, it: bool) {
        self.0.push(it.into());
    }

    fn place(&mut self, (id, path): &(StepId, String), plan: &Plan) {
        self.id(*id, plan);
        self.text(path);
    }

    fn id(&mut self, id: StepId, plan: &Plan) {
        let at = plan.steps().position(|it| it.0 == id);
        self.number(at.expect("a step"));
    }

    fn maybe(&mut self, it: Option<&(StepId, String)>, plan: &Plan) {
        self.flag(it.is_some());
        it.into_iter().for_each(|it| self.place(it, plan));
    }

    /// Why there is no plan, with the place of the crate that is wrong.
    fn refused(&mut self, why: &plan::Error, crates: &[Crate]) {
        let of = |folder: &String| crates.iter().position(|it| it.folder == *folder);
        let named = |name: &String, skipped| {
            let mut at = crates
                .iter()
                .enumerate()
                .filter(|it| it.1.name() == name)
                .map(|it| it.0);
            at.nth(skipped)
        };
        let (tag, at, name) = match why {
            plan::Error::Manifest(manifest::Error::Empty(_)) => (0, Some(0), None),
            plan::Error::Manifest(manifest::Error::BadName(it)) => (1, named(it, 0), None),
            plan::Error::Manifest(manifest::Error::Twice { name, .. }) => (2, named(name, 1), None),
            plan::Error::NoRoot(it) => (3, of(it), None),
            plan::Error::ProgramBelow(it) => (4, of(it), None),
            plan::Error::NotAProgram(_) => (5, Some(0), None),
            plan::Error::NotALibrary(_) => (6, Some(0), None),
            plan::Error::NotBelow(it, dep) => (7, of(it), Some(dep)),
            other => panic!("{other}"),
        };
        self.0.push(tag);
        self.number(at.expect("a crate"));
        name.into_iter().for_each(|it| self.text(it));
    }

    fn plan(&mut self, plan: &Plan) {
        self.number(plan.steps().count());
        for (_, step) in plan.steps() {
            let rank = KINDS.iter().position(|it| *it == step.kind);
            self.number(rank.expect("a step that `prove` or `check` has"));
            self.flag(step.kind.is_reusable());
            self.text(step.kept.as_deref().unwrap_or(""));
            self.text(&step.name());
            self.texts(&step.command);
            self.number(step.inputs.len());
            for (path, from) in &step.inputs {
                self.text(path);
                self.flag(matches!(from, From::Step(_)));
                match from {
                    From::File(it) => self.0.extend(it.as_bytes()),
                    From::Step(id) => self.id(*id, plan),
                    _ => panic!("a new place for an input"),
                }
            }
            self.texts(&step.outputs);
            self.flag(step.has_checkout);
            self.flag(step.kept.is_some());
            self.flag(step.kind.serves_foreign());
        }
        self.number(plan.aims().len());
        plan.aims().iter().for_each(|it| self.aim(it, plan));
        self.number(plan.newest());
        self.number(plan.exports().len());
        for it in plan.exports() {
            self.text(&it.name);
            self.id(it.step, plan);
            self.text(&it.path);
        }
        for key in keys(plan) {
            self.0.extend(key.as_bytes());
        }
    }

    fn aim(&mut self, aim: &Aim, plan: &Plan) {
        self.text(&aim.folder);
        match &aim.claim {
            Claim::Proven { mir } => {
                self.0.push(0);
                self.maybe(mir.as_ref(), plan);
            }
            Claim::Conditional { foreign, axioms } => {
                self.0.push(1);
                self.texts(foreign);
                self.maybe(axioms.as_ref(), plan);
            }
            Claim::Tested { report } => {
                self.0.push(2);
                self.place(report, plan);
            }
            Claim::Trial { only } => {
                self.0.push(3);
                self.texts(only);
            }
            Claim::Unproved => self.0.push(4),
            Claim::Answered { printed, ran } => {
                self.0.push(5);
                self.place(printed, plan);
                self.number(ran.len());
                ran.iter().for_each(|it| self.place(it, plan));
            }
            _ => panic!("a new claim"),
        }
        self.number(aim.needs.len());
        aim.needs.iter().for_each(|it| self.id(*it, plan));
    }
}

/// The key of each step, if each file that a step writes has the key of that for its hash.
fn keys(plan: &Plan) -> Vec<Digest> {
    let toolchain = Toolchain {
        compiler: Digest::from_hash([1; 32]),
        stdlib: "stdlib".to_owned(),
        checkout: "commit".to_owned(),
        sandbox: Digest::from_hash([2; 32]),
    };
    let mut session = Session::new(plan, toolchain, Policy::Afresh, usize::MAX);
    while let Some(order) = session.next() {
        match order {
            Order::Look(id, _) => session.found(id, Found::Nothing),
            Order::Run(id, it) => {
                let outputs = &plan.step(id).expect("a step").outputs;
                let outputs = outputs.iter().map(|path| (path.clone(), it.key));
                session.ended(id, Ended::Passed(outputs.collect()));
            }
            _ => panic!("a new order"),
        }
    }
    let key = |(id, _)| session.resolved(id).expect("it ran").key;
    plan.steps().map(key).collect()
}

/// What `snek` makes of it: whether each was planned, and the plan.
pub struct Made {
    pub are_planned: Vec<bool>,
    pub plan: Plan,
    /// All of that, as the replay writes it.
    pub answer: Vec<u8>,
}

impl World {
    pub fn question(&self) -> Vec<u8> {
        let mut out = Question::default();
        out.texts(&self.logic.crates);
        out.texts(&self.logic.linux);
        let tools = &self.tools;
        for files in [
            &tools.harness,
            &tools.printing,
            &tools.joining,
            &tools.marking,
        ] {
            out.files(files, |_| false);
        }
        out.text(&self.root);
        out.number(self.entries.len());
        for (folder, text) in &self.entries {
            out.text(folder);
            out.text(text);
        }
        for at in 0..if self.is_asked { self.entries.len() } else { 0 } {
            out.0.push(1);
            out.number(at);
        }
        self.added.iter().for_each(|it| out.added(it));
        out.0
    }

    pub fn manifest(&self) -> Manifest {
        let root = toml::from_str(&self.root).expect("the root's file");
        let entries = self.entries.iter();
        let entries = entries.map(|it| (it.0.clone(), toml::from_str(it.1).expect("a crate's")));
        Manifest::new(root, entries.collect::<Vec<_>>()).expect("a manifest")
    }

    pub fn made(&self) -> Made {
        let manifest = self.manifest();
        let mut out = Answer::default();
        out.0.push(1);
        for folder in self.entries.keys().filter(|_| self.is_asked) {
            out.0.push(1);
            out.texts(&manifest.chain(folder).expect("its chain"));
            let wanted = manifest.wanted(folder);
            out.flag(wanted.is_some());
            if let Some(it) = wanted {
                out.texts(&it.shown);
                out.texts(&it.exports);
                out.texts(&it.interpreted);
                out.texts(&Vec::from_iter(it.calls));
            }
            out.flag(manifest.foreign(folder).is_some());
        }
        let (mut plan, mut are_planned) = (Plan::new(), Vec::new());
        for it in &self.added {
            let mut crates = it.crates.clone();
            if !it.has_own {
                let mut before = Vec::new();
                let last = crates.len().saturating_sub(1);
                for (index, one) in crates.iter_mut().enumerate() {
                    let folder = one.folder.strip_prefix("rattle/");
                    let folder = folder.filter(|it| index != last && manifest.has(it));
                    one.below = manifest.seen(folder, before.clone());
                    before.push(one.name().to_owned());
                }
            }
            let printing = it.printing.as_ref();
            let done = plan.add(&crates, &it.mode, &self.logic, &self.tools, printing);
            out.flag(done.is_ok());
            if let Err(why) = &done {
                out.refused(why, &crates);
            }
            are_planned.push(done.is_ok());
        }
        out.plan(&plan);
        Made {
            are_planned,
            plan,
            answer: out.0,
        }
    }

    /// Asks both, which have to answer the same.
    pub fn compare(&self) -> Made {
        let made = self.made();
        let answer = snek_maker::replay(&self.question());
        if answer != made.answer {
            let at = answer
                .iter()
                .zip(&made.answer)
                .take_while(|it| it.0 == it.1);
            let at = at.count();
            let around = |it: &[u8]| {
                let text = &it[at.saturating_sub(400).min(it.len())..(at + 400).min(it.len())];
                String::from_utf8_lossy(text).replace('\0', "")
            };
            panic!(
                "at {at} of {}\n--- Rattle\n{}\n--- snek\n{}",
                made.answer.len(),
                around(&answer),
                around(&made.answer)
            );
        }
        made
    }
}
