//! Writes a plan and what a session was told as `rattle/snek_ledger/src/replay.rt` reads it.

use snek::Digest;
use snek::ledger::Standing;
use snek::plan::{Aim, Claim, From, Plan, Step, StepId};
use snek::session::{Outputs, Toolchain};
use std::collections::BTreeMap;

/// What a session was told of a step.
pub enum Told {
    Passed(Outputs),
    Found(Outputs),
    Failed,
    Missing,
}

pub struct Transcript<'a> {
    pub bytes: Vec<u8>,
    plan: &'a Plan,
    numbers: BTreeMap<StepId, usize>,
}

impl<'a> Transcript<'a> {
    pub fn new(plan: &'a Plan, toolchain: &Toolchain) -> Self {
        let numbers = plan.steps().enumerate().map(|(at, (id, _))| (id, at));
        let mut it = Transcript {
            bytes: Vec::new(),
            plan,
            numbers: numbers.collect(),
        };
        it.bytes.extend(toolchain.compiler.as_bytes());
        it.text(&toolchain.stdlib);
        it.text(&toolchain.checkout);
        it.bytes.extend(toolchain.worker.as_bytes());
        it.bytes.extend(toolchain.image_tools.as_bytes());
        it.bytes.extend(toolchain.sandbox.as_bytes());
        it.number(plan.steps().count());
        let mut names = Vec::new();
        for (_, step) in plan.steps() {
            let about = names.iter().position(|it| *it == &step.crate_name);
            it.number(about.unwrap_or(names.len()));
            if about.is_none() {
                names.push(&step.crate_name);
            }
            it.step(step);
        }
        it
    }

    fn step(&mut self, step: &Step) {
        self.texts(&step.command);
        self.number(step.inputs.len());
        for (path, from) in &step.inputs {
            self.text(path);
            match from {
                From::File(digest) => {
                    self.bytes.push(0);
                    self.bytes.extend(digest.as_bytes());
                }
                From::Step(id) => {
                    self.bytes.push(1);
                    self.id(*id);
                }
                _ => panic!("a new place for an input"),
            }
        }
        self.texts(&step.outputs);
        // What our plan calls a step isn't there, as only its command says what ran. The Rust also asks that the two agree, as
        // they do in every plan here.
        let flags = [
            step.has_checkout,
            step.kept.is_some(),
            step.kind.serves_foreign(),
        ];
        self.bytes.extend(flags.map(u8::from));
    }

    pub fn number(&mut self, it: usize) {
        let it = u16::try_from(it).expect("a transcript has numbers of 16 bits");
        self.bytes.extend(it.to_le_bytes());
    }

    /// One that isn't in the plan is past its end here too.
    pub fn id(&mut self, id: StepId) {
        let count = self.plan.steps().count();
        self.number(self.numbers.get(&id).copied().unwrap_or(count));
    }

    pub fn text(&mut self, it: &str) {
        self.number(it.len());
        self.bytes.extend(it.as_bytes());
    }

    pub fn texts(&mut self, them: &[String]) {
        self.number(them.len());
        them.iter().for_each(|it| self.text(it));
    }

    fn place(&mut self, (id, path): &(StepId, String)) {
        self.id(*id);
        self.text(path);
    }

    /// Asks for a step's keys.
    pub fn asks(&mut self, id: StepId) {
        self.bytes.push(0);
        self.id(id);
    }

    pub fn tells(&mut self, id: StepId, told: &Told) {
        let (tag, files) = match told {
            Told::Passed(files) => (1, Some(files)),
            Told::Found(files) => (2, Some(files)),
            Told::Failed => (3, None),
            Told::Missing => (4, None),
        };
        self.bytes.push(tag);
        self.id(id);
        if let Some(files) = files {
            self.files(files);
        }
    }

    pub fn files(&mut self, files: &Outputs) {
        self.number(files.len());
        for (path, digest) in files {
            self.text(path);
            self.bytes.extend(digest.as_bytes());
        }
    }

    /// Asks what is known of a claim.
    pub fn settles(&mut self, aim: &Aim) {
        self.bytes.push(5);
        self.aim(aim);
    }

    pub fn aim(&mut self, aim: &Aim) {
        let (tag, place) = match &aim.claim {
            Claim::Proven { mir: None } => (0, None),
            Claim::Proven { mir: Some(it) } => (1, Some(it)),
            Claim::Conditional { axioms: None, .. } => (2, None),
            Claim::Conditional {
                axioms: Some(it), ..
            } => (3, Some(it)),
            Claim::Tested { report, .. } => (4, Some(report)),
            Claim::Trial { .. } => (5, None),
            Claim::Unproved => (6, None),
            Claim::Answered { printed, .. } => (7, Some(printed)),
            _ => panic!("a new claim"),
        };
        self.bytes.push(tag);
        if let Some(place) = place {
            self.place(place);
        }
        self.number(aim.needs.len());
        aim.needs.iter().for_each(|it| self.id(*it));
    }
}

/// Reads what `replay` answered.
pub struct Answers<'a> {
    pub left: &'a [u8],
    pub plan: &'a Plan,
}

impl Answers<'_> {
    pub fn byte(&mut self) -> u8 {
        let (first, rest) = self.left.split_first().expect("an answer");
        self.left = rest;
        *first
    }

    fn digest(&mut self) -> Digest {
        let (first, rest) = self.left.split_first_chunk().expect("a hash");
        self.left = rest;
        Digest::from_hash(*first)
    }

    /// The hashes of the toolchain and of the command, and the key.
    pub fn keys(&mut self) -> Option<[Digest; 3]> {
        (self.byte() == 1).then(|| [self.digest(), self.digest(), self.digest()])
    }

    fn number(&mut self) -> usize {
        usize::from(u16::from_le_bytes([self.byte(), self.byte()]))
    }

    fn names(&mut self) -> Vec<String> {
        let count = self.number();
        let names = (0..count).map(|_| {
            let step = self.plan.steps().nth(self.number());
            step.map(|it| it.1.name()).unwrap_or_default()
        });
        names.collect()
    }

    /// Whether this is what `snek` says, of a claim that names a file or doesn't.
    /// Whether it took a claim about what ran.
    pub fn is_good(&mut self) -> bool {
        match self.byte() {
            12 => {
                self.digest();
                true
            }
            15 => true,
            16 => {
                self.names();
                self.names();
                false
            }
            tag => panic!("{tag} for what ran"),
        }
    }

    pub fn agrees(&mut self, standing: &Standing, names_file: bool) -> bool {
        let tag = self.byte();
        match standing {
            Standing::Proven(it) => {
                tag == 10
                    && it.mir().is_some() == names_file
                    && names_file.then(|| self.digest()) == it.mir()
            }
            Standing::Conditional(it) => {
                tag == 11
                    && it.list().is_some() == names_file
                    && names_file.then(|| self.digest()) == it.list()
            }
            Standing::Tested(it) => tag == 12 && self.digest() == it.report(),
            Standing::Trial(_) => tag == 13,
            Standing::Unproved => tag == 14,
            Standing::Answered => tag == 15,
            Standing::Failed { steps, blocked } => {
                tag == 16 && self.names() == *steps && self.names() == *blocked
            }
            Standing::Unknown => tag == 17,
            _ => panic!("a new standing"),
        }
    }
}
