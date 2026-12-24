//! Compares what `rattle/snek_plan` says of a claim about some crates with what `snek` says of it.
//!
//! `snek` trusts its own plan, and the Rattle checks it. So the two agree, but that the Rattle says `proven` only of a plan that is
//! the one that `snek` makes for these crates as they are now. That is asked here by making it again.

extern crate alloc;

// `simulate.rs` finds these in `snek`, whose tests it belongs to.
use snek::{Digest, answers, ledger, plan, session};

#[path = "../../../snek/src/simulate.rs"]
#[allow(dead_code, reason = "`snek`'s own tests use the rest")]
mod simulate;
#[path = "../ledger/transcript.rs"]
#[allow(dead_code, reason = "the ledger's test uses the rest")]
mod transcript;

use ledger::{Standing, settle};
use plan::{Aim, Claim, Crate, From, Level, Logic, Mode, Plan, Step, StepId};
use session::Policy;
use simulate::{Random, World, file, foreign, library, program, stacked, toolchain, tools};
use std::collections::{BTreeMap, BTreeSet};
use transcript::{Answers, Told, Transcript};

const PROVE: Mode = Mode::Prove { executable: None };

/// What a claim is about: the last of these crates, each after those that it uses.
#[derive(Clone)]
struct Subject {
    logic: Logic,
    chain: Vec<Crate>,
    as_program: bool,
}

/// A plan and the crates that it was made for.
struct Planned {
    plan: Plan,
    crates: Vec<Crate>,
    /// How many of its first claims are about the same crates before an edit.
    older: usize,
}

/// Paths that sort in another way by their folders than by their letters, and some that no part of a proof has.
fn full(mut one: Crate) -> Crate {
    let paths = [
        "README.md",
        "proofs/Impls.antt",
        "proofs/Impls/It.antt",
        "proofs/Implsx.antt",
        "proofs/lib.antt",
        "proofs/notes.txt",
        "specs/Spec/In.antt",
        "specs/specs/It.antt",
        "specsx/It.antt",
        "src/lib/a.rt",
    ];
    let name = one.name().to_owned();
    let paths = paths.map(|it| (it.to_owned(), file(&format!("{name}/{it}"))));
    one.files.extend(paths);
    one
}

/// A library and a program, some of whose files only the program has.
fn both(name: &str) -> Crate {
    let mut it = full(library(name));
    let own = [
        "src/main.rt",
        "src/lib/a.rt",
        "proofs/lib.antt",
        "specs/Spec.antt",
    ];
    let own = own.map(ToOwned::to_owned);
    it.files.insert(own[0].clone(), file(name));
    it.of_program = own.into();
    it
}

/// Each mode that a claim of `Proven` can come from, and some others, with one crate to three.
fn plans() -> Vec<Planned> {
    let prove = |executable| Mode::Prove { executable };
    let modes = [
        PROVE,
        prove(Some(Level::Default)),
        prove(Some(Level::O3)),
        Mode::Tests,
        Mode::Trial { only: Vec::new() },
        Mode::Unproved,
        Mode::Linked(foreign()),
    ];
    let mut calling = library("a");
    calling.is_foreign = true;
    let chains = [
        vec![library("a")],
        vec![program("a")],
        vec![full(library("a")), both("b")],
        vec![both("a"), full(library("b")), full(program("c"))],
        vec![calling, library("b")],
    ];
    let mut plans = Vec::new();
    for crates in chains.map(|it| stacked(&it)) {
        for mode in &modes {
            let mut plan = Plan::new();
            let made = plan.add(
                &crates,
                mode,
                &simulate::logic(),
                &tools(),
                Some(&simulate::printing()),
            );
            if made.is_ok() {
                let crates = crates.clone();
                let older = 0;
                plans.push(Planned {
                    plan,
                    crates,
                    older,
                });
            }
        }
    }
    let mut add = |versions: &[&[Crate]]| {
        let mut plan = Plan::new();
        let mut older = 0;
        for crates in versions {
            older = plan.aims().len();
            let made = plan.add(crates, &PROVE, &simulate::logic(), &tools(), None);
            made.expect("a plan");
        }
        let crates = versions.last().expect("one").to_vec();
        plans.push(Planned {
            plan,
            crates,
            older,
        });
    };
    // Some crates use only some of those before them, so a claim about one of those is about fewer crates than the plan has.
    let mut crates = stacked(&[library("a"), library("b"), library("d"), program("c")]);
    crates[1].below.clear();
    crates[2].below.remove(0);
    add(&[&crates]);
    // An edit, after which each step is there twice.
    let mut edited = crates.clone();
    let path = "src/lib.rt".to_owned();
    edited[0].files.insert(path.clone(), file("edited"));
    edited[1].files.insert(path, file("edited too"));
    add(&[&crates, &edited]);
    plans
}

impl Planned {
    /// What the plan's own claim is about.
    fn subject(&self, aim: &Aim) -> Subject {
        let is_it = |it: &&Crate| it.folder == aim.folder;
        let last = self.crates.iter().find(is_it).expect("its crate");
        let below = self
            .crates
            .iter()
            .filter(|it| last.below.iter().any(|name| name == it.name()));
        Subject {
            logic: simulate::logic(),
            chain: below.chain([last]).cloned().collect(),
            as_program: matches!(
                aim.claim,
                Claim::Proven { mir: Some(_) }
                    | Claim::Conditional {
                        axioms: Some(_),
                        ..
                    }
            ),
        }
    }
}

/// The plans that `snek` makes for these crates, each with its claim.
fn remade(of: &Subject) -> Vec<(Plan, Aim)> {
    let Some((last, others)) = of.chain.split_last() else {
        return Vec::new();
    };
    // `snek` takes a crate for a program if it has the root of one, unless another uses it.
    let mut above = library("above");
    above.below = of.chain.iter().map(|it| it.name().to_owned()).collect();
    let crates = of.chain.iter().chain((!of.as_program).then_some(&above));
    let crates: Vec<Crate> = crates.cloned().collect();
    let has_all = others
        .iter()
        .all(|it| last.below.iter().any(|name| name == it.name()));
    if !has_all || of.as_program && !last.files.contains_key("src/main.rt") {
        return Vec::new();
    }
    let levels = [None, Some(Level::Default), Some(Level::O3)];
    let levels = levels.into_iter().take(if of.as_program { 3 } else { 1 });
    let made = levels.filter_map(|executable| {
        let mut plan = Plan::new();
        plan.add(
            &crates,
            &Mode::Prove { executable },
            &of.logic,
            &tools(),
            None,
        )
        .ok()?;
        let aim = plan.aims().get(others.len())?.clone();
        Some((plan, aim))
    });
    made.collect()
}

/// Whether the claim is what `snek` claims of these crates, by the same steps.
fn is_remade(plan: &Plan, aim: &Aim, of: &Subject) -> bool {
    remade(of).iter().any(|(other, wanted)| {
        let same: BTreeMap<StepId, StepId> = wanted
            .needs
            .iter()
            .copied()
            .zip(aim.needs.iter().copied())
            .collect();
        let place = |it: &(StepId, String)| (same.get(&it.0).copied(), it.1.clone());
        let claims = match (&aim.claim, &wanted.claim) {
            (Claim::Proven { mir: None }, Claim::Proven { mir: None }) => true,
            (Claim::Proven { mir: Some(it) }, Claim::Proven { mir: Some(other) }) => {
                (Some(it.0), it.1.clone()) == place(other)
            }
            _ => false,
        };
        let is_same = |(id, own): (&StepId, &StepId)| {
            let (Some(it), Some(other)) = (plan.step(*own), other.step(*id)) else {
                return false;
            };
            let inputs = other.inputs.iter().map(|(path, from)| {
                let from = match from {
                    From::Step(id) => same.get(id).map(|it| From::Step(*it)),
                    it => Some(*it),
                };
                (path.clone(), from)
            });
            let own = it
                .inputs
                .iter()
                .map(|(path, from)| (path.clone(), Some(*from)));
            it.command == other.command
                && it.outputs == other.outputs
                && it.has_checkout == other.has_checkout
                && inputs.eq(own)
        };
        claims
            && wanted.needs.len() == aim.needs.len()
            && wanted.needs.iter().zip(&aim.needs).all(is_same)
    })
}

fn tells(transcript: &mut Transcript<'_>, of: &Subject) {
    transcript.texts(&of.logic.crates);
    transcript.texts(&of.logic.linux);
    transcript.number(of.chain.len());
    for one in &of.chain {
        transcript.text(one.name());
        let mut files: Vec<_> = one.files.iter().collect();
        files.sort_by(|a, b| a.0.split('/').cmp(b.0.split('/')));
        transcript.number(files.len());
        for (path, digest) in files {
            transcript.text(path);
            transcript.bytes.extend(digest.as_bytes());
            transcript.bytes.push(one.of_program.contains(path).into());
        }
        transcript.texts(&one.below);
        transcript.bytes.push(one.is_foreign.into());
    }
    transcript.bytes.push(of.as_program.into());
}

/// One question, by what was spoiled for it.
struct Asked {
    what: &'static str,
    aim: Aim,
    of: Subject,
}

/// How often both said `proven`, and how often only `snek` did, of each thing that was spoiled.
type Seen = BTreeMap<&'static str, [usize; 2]>;

fn compare(plan: &Plan, world: &mut World, asked: &[Asked], random: &mut Random, seen: &mut Seen) {
    let session = world.run(plan, Policy::Afresh, 3, random);
    let mut transcript = Transcript::new(plan, &toolchain());
    for (id, _, files) in &world.told {
        let told = files.clone().map_or(Told::Failed, Told::Passed);
        transcript.tells(*id, &told);
    }
    for it in asked {
        transcript.bytes.push(6);
        tells(&mut transcript, &it.of);
        transcript.aim(&it.aim);
    }
    let out = snek_plan::replay(&transcript.bytes);
    let left: &[u8] = &out;
    let mut answers = Answers { left, plan };
    for _ in &world.told {
        assert_eq!(answers.byte(), 1);
    }
    for it in asked {
        let standing = settle(&session, &it.aim);
        let is_proven = matches!(standing, Standing::Proven(_));
        let is_refused = is_proven && !is_remade(plan, &it.aim, &it.of);
        let names_file = matches!(
            it.aim.claim,
            Claim::Proven { mir: Some(_) }
                | Claim::Conditional {
                    axioms: Some(_),
                    ..
                }
        );
        let nothing = Standing::Failed {
            steps: Vec::new(),
            blocked: Vec::new(),
        };
        let wanted = if is_refused { &nothing } else { &standing };
        let agrees = answers.agrees(wanted, names_file);
        assert!(agrees, "{}: {wanted:?} {:?}", it.what, it.aim);
        if is_proven {
            seen.entry(it.what).or_default()[usize::from(is_refused)] += 1;
        }
    }
    assert!(answers.left.is_empty());
}

fn pick<'a, T>(list: &'a [T], random: &mut Random) -> &'a T {
    &list[random.below(list.len())]
}

/// The plan with one step that isn't what it was.
fn spoiled_plan(plan: &Plan, random: &mut Random) -> (&'static str, Plan) {
    let steps: Vec<_> = plan.steps().collect();
    let (id, step) = *pick(&steps, random);
    let mut step: Step = step.clone();
    let path = step
        .inputs
        .keys()
        .nth(random.below(step.inputs.len().max(1)))
        .cloned();
    // One before it that writes the same path.
    let other = path.as_ref().and_then(|path| {
        let own = step.inputs.get(path);
        let mut before = steps.iter().take_while(|it| it.0 != id);
        let is_other =
            |it: &&(StepId, &Step)| it.1.outputs.contains(path) && own != Some(&From::Step(it.0));
        before.find(is_other).map(|it| From::Step(it.0))
    });
    let what = match (random.below(8), path) {
        (0, _) => {
            step.has_checkout ^= true;
            "it sees the checkout"
        }
        (1, _) => {
            step.command.insert(
                (2 + random.below(3)).min(step.command.len()),
                "--tests".to_owned(),
            );
            "it keeps its tests"
        }
        (2, _) => {
            let at = 3 + random.below(step.command.len().max(4) - 3);
            step.command
                .get_mut(at)
                .into_iter()
                .for_each(|it| it.push('x'));
            "another word"
        }
        (3, Some(path)) => {
            step.inputs.insert(path, From::File(file("another")));
            "another file"
        }
        (4, Some(path)) => {
            step.inputs.remove(&path);
            "a missing input"
        }
        (5, _) => {
            let paths = ["/stdlib/rattle", "/proofs/b.rtb", "/crates/a/src/new.rt"];
            let path = (*pick(&paths, random)).to_owned();
            step.inputs.insert(path, From::File(file("ours")));
            "a file of ours"
        }
        (6 | 7, Some(path)) if other.is_some() => {
            step.inputs.extend(other.map(|it| (path, it)));
            "another step's output"
        }
        _ => {
            step.outputs.push("/proofs/more".to_owned());
            "another output"
        }
    };
    (what, plan.replaced(id, step))
}

/// Crates that aren't what they were when the plan was made.
fn spoiled_subject(of: &Subject, random: &mut Random) -> (&'static str, Subject) {
    let mut of = of.clone();
    let count = of.chain.len();
    let at = random.below(count);
    let one = &mut of.chain[at];
    let path = one
        .files
        .keys()
        .nth(random.below(one.files.len()))
        .cloned()
        .expect("a file");
    let what = match random.below(12) {
        0 => {
            one.files.insert(path, file("edited"));
            "an edited file"
        }
        1 => {
            one.files.remove(&path);
            "a deleted file"
        }
        2 => {
            let paths = [
                "src/new.rt",
                "specs/New.antt",
                "lemmas/New.antt",
                "proofs/New.antt",
                "proofs/Impls/New.antt",
                "proofs/new",
                "new",
            ];
            one.files
                .insert((*pick(&paths, random)).to_owned(), file("new"));
            "a new file"
        }
        3 => {
            if !one.of_program.remove(&path) {
                one.of_program.insert(path);
            }
            "a file of the program"
        }
        4 => {
            one.folder = format!(
                "rattle/{}",
                pick(&["std", "d", "A", "", "0", "a", "b", "a-b"], random)
            );
            "another name"
        }
        5 => {
            one.is_foreign ^= true;
            "a foreign crate"
        }
        6 => {
            one.below.pop();
            "one that isn't used"
        }
        7 => {
            one.below
                .push((*pick(&["a", "b", "d", "std"], random)).to_owned());
            "one more that is used"
        }
        8 => {
            of.chain.remove(at);
            "one crate less"
        }
        9 => {
            of.chain.insert(at, library(pick(&["a", "d"], random)));
            "one crate more"
        }
        10 => {
            of.as_program ^= true;
            "another role"
        }
        _ => {
            let list = [&mut of.logic.crates, &mut of.logic.linux];
            let list = list.into_iter().nth(random.below(2)).expect("one");
            match random.below(3) {
                0 => list.push("More".to_owned()),
                1 => list.reverse(),
                _ => list.truncate(1),
            }
            "another logic"
        }
    };
    (what, of)
}

/// A claim that rests on other steps, or says more.
fn spoiled_aim(plan: &Plan, aim: &Aim, random: &mut Random) -> (&'static str, Aim) {
    let mut it = aim.clone();
    let ids: Vec<StepId> = plan.steps().map(|it| it.0).collect();
    let at = random.below(it.needs.len());
    let what = match random.below(6) {
        0 => {
            it.needs.remove(at);
            "a step less"
        }
        1 => {
            it.needs.insert(at, *pick(&ids, random));
            "a step more"
        }
        2 => {
            it.needs.swap(0, at);
            "another order"
        }
        3 => {
            it.needs = pick(plan.aims(), random).needs.clone();
            "the steps of another claim"
        }
        4 => {
            it.claim = pick(plan.aims(), random).claim.clone();
            "the claim of others"
        }
        _ => {
            let id = *pick(&it.needs, random);
            let path = plan.step(id).and_then(|it| it.outputs.first().cloned());
            let mir = path.map(|path| (id, path));
            it.claim = Claim::Proven { mir };
            "another claim"
        }
    };
    (what, it)
}

#[test]
fn proven_is_said_only_of_the_plan_for_these_crates() {
    let plans = plans();
    let mut random = Random(1);
    let mut seen = Seen::new();
    for it in &plans {
        let own = |plan: &Plan, what| {
            let aims = plan.aims().iter().enumerate();
            let own = aims.map(|(at, aim)| Asked {
                what: if at < it.older { "older crates" } else { what },
                aim: aim.clone(),
                of: it.subject(aim),
            });
            own.collect::<Vec<_>>()
        };
        // As it is, all that `snek` proves is proven.
        let mut asked = own(&it.plan, "nothing");
        for aim in it.plan.aims() {
            let of = it.subject(aim);
            for _ in 0..60 {
                let (what, spoiled) = spoiled_subject(&of, &mut random);
                asked.push(Asked {
                    what,
                    aim: aim.clone(),
                    of: spoiled,
                });
                let (what, spoiled) = spoiled_aim(&it.plan, aim, &mut random);
                asked.push(Asked {
                    what,
                    aim: spoiled,
                    of: of.clone(),
                });
            }
        }
        compare(
            &it.plan,
            &mut World::default(),
            &asked,
            &mut random,
            &mut seen,
        );
        for round in 0..40 {
            let (what, plan) = spoiled_plan(&it.plan, &mut random);
            let mut world = World::default();
            if round % 8 == 0 {
                let steps: Vec<_> = plan.steps().map(|it| it.1.name()).collect();
                world.failing = BTreeSet::from([pick(&steps, &mut random).clone()]);
            }
            compare(&plan, &mut world, &own(&plan, what), &mut random, &mut seen);
        }
    }
    let nothing = seen.remove("nothing").expect("the plans as they are");
    assert!(nothing[0] > 10 && nothing[1] == 0, "{nothing:?}");
    // Each decides something, but for one: a claim doesn't need the step that wrote that output, so `snek` doesn't prove it either.
    let deciding = seen.iter().filter(|it| it.1[1] > 0);
    let deciding: BTreeSet<_> = deciding.map(|it| *it.0).collect();
    let never: Vec<_> = seen.keys().filter(|it| !deciding.contains(*it)).collect();
    assert_eq!(never, [&"another step's output"], "{seen:?}");
    assert_eq!(deciding.len(), 26, "{seen:?}");
}
