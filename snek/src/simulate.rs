//! Crates that aren't there, and steps that only pretend to run. For tests.

use crate::Digest;
use crate::answers::Wanted;
use crate::ledger::{self, Standing};
use crate::plan::{Crate, Foreign, Kind, Logic, Mode, Plan, Printing, Step, StepId, Tools};
use crate::session::{Ended, Found, Order, Outputs, Policy, Session, State, Toolchain};
use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// The same numbers each time.
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 33) as usize % end
    }
}

/// A file whose text after `#` is a comment, which no step's output depends on.
pub fn file(text: &str) -> Digest {
    Digest::of(text.as_bytes())
}

/// A crate with a file of each kind.
pub fn library(name: &str) -> Crate {
    let files = [
        "src/lib.rt",
        "src/inner.rt",
        "specs/Spec.antt",
        "lemmas/Lemma.antt",
        "proofs/lib/f.antt",
    ];
    let files = files.map(|it| (it.to_owned(), file(&format!("{name}/{it}"))));
    Crate {
        folder: format!("rattle/{name}"),
        name: name.to_owned(),
        files: files.into(),
        below: Vec::new(),
        is_foreign: false,
        of_program: BTreeSet::new(),
    }
}

pub fn program(name: &str) -> Crate {
    let mut it = library(name);
    let root = it.files.remove("src/lib.rt").unwrap();
    it.files.insert("src/main.rt".to_owned(), root);
    it
}

/// What a program's `snek.toml` says of its foreign code.
pub fn foreign() -> Foreign {
    let sources = ["image.sh", "native/udp.c"];
    Foreign {
        image: "image.sh".to_owned(),
        sources: sources.map(|it| (it.to_owned(), file(it))).into(),
        axioms: ("list.axioms".to_owned(), Some(file("axioms"))),
        stack: 1 << 20,
    }
}

pub fn tools() -> Tools {
    let named = |list: &[&str]| list.iter().map(|it| ((*it).to_owned(), file(it))).collect();
    Tools {
        native_x64: false,
        harness: named(&["src/main.rt", "src/protocol.rt"]),
        printing: named(&["ours/mirtext/src/main.rt", "ours/interpret/src/main.rt"]),
        joining: named(&["ours/corpus/join/src/main.rt"]),
        marking: named(&["ours/lines/src/main.rt"]),
        hosted_helpers: BTreeMap::new(),
        stale_helpers: BTreeMap::new(),
        hosted_tooling: BTreeMap::new(),
        hosted_packages: BTreeMap::new(),
    }
}

pub fn logic() -> Logic {
    let list = |it: &str| it.split(' ').map(ToOwned::to_owned).collect();
    Logic {
        crates: list("Base Rattle"),
        linux: list("Base Rattle Linux"),
    }
}

pub fn printing() -> Printing {
    let list = |it: &str| [it.to_owned()].into();
    Printing {
        wanted: Wanted {
            shown: Vec::new(),
            exports: list("a::f"),
            interpreted: list("a::f_cases"),
            calls: None,
        },
        cases: Some([("a::f_cases".to_owned(), file("cases"))].into()),
    }
}

/// The same crates, each of which can use all before it.
pub fn stacked(crates: &[Crate]) -> Vec<Crate> {
    let mut below = Vec::new();
    let each = crates.iter().map(|it| {
        let own = Crate {
            below: below.clone(),
            ..it.clone()
        };
        below.push(it.name().to_owned());
        own
    });
    each.collect()
}

pub fn plan(crates: &[Crate], mode: &Mode) -> Plan {
    let mut plan = Plan::new();
    let crates = stacked(crates);
    plan.add(&crates, mode, &logic(), &tools(), None).unwrap();
    plan
}

pub fn toolchain() -> Toolchain {
    Toolchain {
        compiler: file("rattle"),
        stdlib: "stdlib".to_owned(),
        checkout: "commit".to_owned(),
        worker: file("worker"),
        image_tools: file("image-tools"),
        sandbox: file("sandbox"),
    }
}

/// Steps that fail and a cache that lasts.
#[derive(Default)]
pub struct World {
    pub cache: BTreeMap<Digest, Outputs>,
    /// The names of steps that fail.
    pub failing: BTreeSet<String>,
    /// The names of steps whose sandbox breaks.
    pub breaking: BTreeSet<String>,
    /// Files that say the same as another, but for a comment.
    pub comments: BTreeMap<Digest, Digest>,
    /// The names of steps that pass, and leave out a file.
    pub lacking: BTreeSet<String>,
    /// The names of the steps that ran, in the order in which they started.
    pub ran: Vec<String>,
    /// What the session was told of steps, in that order: whether it ran now, and its outputs if it passed.
    pub told: Vec<(StepId, bool, Option<Outputs>)>,
}

impl World {
    /// What a step makes of its inputs: the same for the same meaning.
    fn make(&self, step: &Step, inputs: &Outputs) -> Outputs {
        let meanings: Vec<_> = inputs
            .values()
            .map(|it| *self.comments.get(it).unwrap_or(it))
            .collect();
        let made = |path: &String| {
            let parts = step.command.iter().map(|it| it.as_bytes());
            Digest::of_parts(
                parts
                    .chain([path.as_bytes()])
                    .chain(meanings.iter().map(|it| it.as_bytes() as &[u8])),
            )
        };
        let is_lacking = self.lacking.contains(&step.name());
        let outputs = step.outputs.iter().skip(is_lacking.into());
        outputs.map(|it| (it.clone(), made(it))).collect()
    }

    /// Runs a plan to its end, whose steps end in any order.
    pub fn run<'a>(
        &mut self,
        plan: &'a Plan,
        policy: Policy,
        jobs: usize,
        random: &mut Random,
    ) -> Session<'a> {
        self.ran.clear();
        self.told.clear();
        let mut session = Session::new(plan, toolchain(), policy, jobs);
        let mut running: Vec<(StepId, Digest, Ended)> = Vec::new();
        let mut seen = BTreeSet::new();
        loop {
            // It may as well ask later.
            if running.is_empty() || random.below(3) > 0 {
                match session.next() {
                    Some(Order::Look(id, resolved)) => {
                        let found = self.cache.get(&resolved.key).cloned();
                        self.told.push((id, false, found.clone()));
                        session.found(id, found.map_or(Found::Nothing, Found::Whole));
                        continue;
                    }
                    Some(Order::Run(id, resolved)) => {
                        assert_ne!(policy, Policy::OnlyLook);
                        assert!(seen.insert(id), "a step ran twice");
                        let step = plan.step(id).unwrap();
                        assert!(
                            step.inputs.keys().eq(resolved.inputs.keys()),
                            "it lacks an input"
                        );
                        let name = step.name();
                        let ended = if self.failing.contains(&name) {
                            Ended::Refused
                        } else if self.breaking.contains(&name) {
                            Ended::Broken("no sandbox".to_owned())
                        } else {
                            Ended::Passed(self.make(step, &resolved.inputs))
                        };
                        self.ran.push(name);
                        running.push((id, resolved.key, ended));
                        assert!(running.len() <= jobs, "too many at once");
                        continue;
                    }
                    None if running.is_empty() => break,
                    _ => {}
                }
            }
            let (id, key, ended) = running.swap_remove(random.below(running.len()));
            if let Ended::Passed(outputs) = &ended
                && plan.step(id).unwrap().kind != Kind::Trial
            {
                self.cache.insert(key, outputs.clone());
            }
            let outputs = match &ended {
                Ended::Passed(outputs) => Some(outputs.clone()),
                _ => None,
            };
            self.told.push((id, true, outputs));
            session.ended(id, ended);
        }
        for (id, step) in plan.steps() {
            assert!(
                !matches!(session.state(id), State::Waiting | State::Busy),
                "{} hangs",
                step.name()
            );
        }
        session
    }

    /// The same, with what it showed of each crate's folder.
    pub fn standings(&mut self, plan: &Plan, policy: Policy) -> BTreeMap<String, Standing> {
        let session = self.run(plan, policy, 3, &mut Random(1));
        let aims = plan.aims().iter();
        aims.map(|it| {
            (
                it.folder.clone(),
                ledger::settle(&session, it).expect("valid simulated ledger"),
            )
        })
        .collect()
    }
}
