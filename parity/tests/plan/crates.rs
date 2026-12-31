//! The crates that claims are about, and ways to spoil them and their plans.

use crate::plan::{Aim, Claim, Crate, From, Level, Logic, Mode, Plan, Step, StepId};
use crate::simulate::{Random, file, library, logic, tools};
use crate::transcript::Transcript;
use std::collections::BTreeMap;

/// What a claim is about: the last of these crates, each after those that it uses.
#[derive(Clone)]
pub struct Subject {
    pub logic: Logic,
    pub chain: Vec<Crate>,
    pub as_program: bool,
}

/// Paths that sort in another way by their folders than by their letters, and some that no part of a proof has.
pub fn full(mut one: Crate) -> Crate {
    let paths = [
        "README.md",
        "lemmas/ForTests/L.antt",
        "proofs/ForTests.antt",
        "proofs/ForTests/Sub.antt",
        "proofs/ForTestsExtra.antt",
        "proofs/Impls/ForTests.antt",
        "proofs/Impls.antt",
        "specs/ForTests.antt",
        "src/ForTests/Helper.rt",
        "specs/MyForTests.antt",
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
pub fn both(name: &str) -> Crate {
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

/// What a plan's own claim is about, if it was made for these.
pub fn subject(crates: &[Crate], aim: &Aim) -> Subject {
    let is_it = |it: &&Crate| it.folder == aim.folder;
    let last = crates.iter().find(is_it).expect("its crate");
    let below = crates
        .iter()
        .filter(|it| last.below.iter().any(|name| name == it.name()));
    Subject {
        logic: logic(),
        chain: below.chain([last]).cloned().collect(),
        as_program: matches!(
            aim.claim,
            Claim::Proven { mir: Some(_) }
                | Claim::Answered { .. }
                | Claim::Conditional {
                    axioms: Some(_),
                    ..
                }
        ),
    }
}

/// The modes that a claim of `Proven` about these can come from.
pub fn proving(of: &Subject) -> Vec<Mode> {
    let levels = [None, Some(Level::Default), Some(Level::O3)];
    let levels = levels.into_iter().take(if of.as_program { 3 } else { 1 });
    levels
        .map(|executable| Mode::Prove { executable })
        .collect()
}

/// Whether an executable at `-O3` is made with `--notes` and with `--no-fallback`, in each way that `snek prove` can. No other has them.
pub fn diagnosed(mode: &Mode) -> impl Iterator<Item = (bool, bool)> {
    let is_fast = matches!(
        mode,
        Mode::Prove {
            executable: Some(Level::O3)
        }
    );
    let all = [(false, false), (true, false), (false, true), (true, true)];
    all.into_iter().take(if is_fast { 4 } else { 1 })
}

/// The plans that `snek` makes for these crates in these modes, each with its claim.
fn remade(of: &Subject, modes: &[Mode]) -> Vec<(Plan, Aim)> {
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
    let made = modes
        .iter()
        .flat_map(|mode| diagnosed(mode).map(move |it| (mode, it)));
    let made = made.filter_map(|(mode, (notes, no_fallback))| {
        let mut plan = Plan::new().o3_options(notes, no_fallback);
        plan.add(&crates, mode, &of.logic, &tools(), None).ok()?;
        let aim = plan.aims().get(others.len())?.clone();
        Some((plan, aim))
    });
    made.collect()
}

/// What `snek` claims of these crates in one of these modes, if this is the same and rests on the same steps.
pub fn made_again(plan: &Plan, aim: &Aim, of: &Subject, modes: &[Mode]) -> Option<Claim> {
    let is_whole = |wanted: &Aim| wanted.needs.len() == aim.needs.len();
    found(plan, aim, remade(of, modes), is_whole)
}

/// Whether the steps that a claim about what ran starts with are those of a proof of these crates, which is all of the MIR's proof
/// for an answer, and all but the harness for a test.
pub fn rests_on_these(plan: &Plan, aim: &Aim, of: &Subject) -> bool {
    let mut proof = aim.clone();
    let count = of.chain.len() * 5;
    if count == 0 || proof.needs.len() < count {
        return false;
    }
    let wanted = if matches!(aim.claim, Claim::Answered { .. }) {
        let mir = proof.needs[count - 2];
        let name = of.chain.last().map_or("", Crate::name);
        proof.claim = Claim::Proven {
            mir: Some((mir, format!("proofs/{name}.mir"))),
        };
        // Which executable goes with it is up to who asks.
        proof.needs.truncate(count - 1);
        remade(of, &[Mode::Prove { executable: None }])
    } else {
        proof.needs.truncate(count);
        let mut plan = Plan::new();
        let made = plan.add(&of.chain, &Mode::Tests, &of.logic, &tools(), None);
        let wanted = plan.aims().last().filter(|_| made.is_ok()).cloned();
        wanted.map(|it| (plan, it)).into_iter().collect()
    };
    found(plan, &proof, wanted, |_| true).is_some()
}

fn found(
    plan: &Plan,
    aim: &Aim,
    wanted: Vec<(Plan, Aim)>,
    is_whole: impl Fn(&Aim) -> bool,
) -> Option<Claim> {
    let is_it = |(other, wanted): &(Plan, Aim)| {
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
            (Claim::Conditional { axioms: it, .. }, Claim::Conditional { axioms: other, .. }) => {
                it.as_ref().map(|it| (Some(it.0), it.1.clone())) == other.as_ref().map(place)
            }
            (Claim::Tested { .. }, Claim::Tested { .. }) => true,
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
        claims && is_whole(wanted) && wanted.needs.iter().zip(&aim.needs).all(is_same)
    };
    let same = wanted.into_iter().find(is_it);
    same.map(|it| it.1.claim)
}

pub fn tells(transcript: &mut Transcript<'_>, of: &Subject) {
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

pub fn pick<'a, T>(list: &'a [T], random: &mut Random) -> &'a T {
    &list[random.below(list.len())]
}

/// The plan with one step that isn't what it was.
pub fn spoiled_plan(plan: &Plan, random: &mut Random) -> (&'static str, Plan) {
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
pub fn spoiled_subject(of: &Subject, random: &mut Random) -> (&'static str, Subject) {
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
            let folder = pick(&["std", "d", "A", "", "0", "a", "b", "a-b"], random);
            one.folder = format!("rattle/{folder}");
            one.name = folder.replace('-', "_");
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
pub fn spoiled_aim(plan: &Plan, aim: &Aim, random: &mut Random) -> (&'static str, Aim) {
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
