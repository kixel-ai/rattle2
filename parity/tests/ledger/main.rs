//! Compares the ledger in Rattle with `snek`'s own on every answer: each step's keys, whether a result counts, and what is
//! known of each claim. The plans and their runs are those that `snek`'s tests make, and claims that no plan would make.

extern crate alloc;

// `simulate.rs` finds these in `snek`, whose tests it belongs to.
use snek::{Digest, answers, ledger, plan, session};

#[path = "../../../snek/src/simulate.rs"]
#[allow(dead_code, reason = "`snek`'s own tests use the rest")]
mod simulate;
mod transcript;

use ledger::{Standing, settle};
use plan::{Aim, Claim, Crate, Level, Mode, Plan, StepId};
use session::{Outputs, Policy, Session, State};
use simulate::{
    Random, World, foreign, library, logic, printing, program, stacked, toolchain, tools,
};
use std::collections::{BTreeMap, BTreeSet};
use transcript::{Answers, Told, Transcript};

/// Every mode, with crates of one to three.
fn plans() -> Vec<Plan> {
    let mut calling = library("a");
    calling.is_foreign = true;
    let mut both = program("c");
    both.files.extend(library("c").files);
    let image = simulate::file("image");
    let only = |list: &[&str]| Mode::Trial {
        only: list.iter().map(ToString::to_string).collect(),
    };
    let prove = |executable| Mode::Prove { executable };
    let of_library = [
        prove(None),
        Mode::Tests,
        only(&[]),
        only(&["f", "g"]),
        Mode::Foreign,
    ];
    let of_program = [
        prove(None),
        prove(Some(Level::Default)),
        prove(Some(Level::O3)),
        Mode::Unproved,
        Mode::Entry {
            path: "c::f".to_owned(),
        },
        Mode::Marks { functions: image },
        Mode::Foreign,
        Mode::Linked(foreign()),
        Mode::Joined {
            image,
            axioms: Some(["a".to_owned()].into()),
        },
        Mode::Joined {
            image,
            axioms: None,
        },
        only(&["c::"]),
    ];
    let mut plans = Vec::new();
    let mut add = |crates: &[Crate], modes: &[Mode]| {
        for mode in modes {
            for printing in [None, Some(printing())] {
                let mut plan = Plan::new();
                let crates = stacked(crates);
                if plan
                    .add(&crates, mode, &logic(), &tools(), printing.as_ref())
                    .is_ok()
                {
                    plans.push(plan);
                }
            }
        }
    };
    for below in [library("a"), calling] {
        add(&[below.clone(), library("b")], &of_library);
        add(&[below.clone(), library("b"), both.clone()], &of_program);
        add(&[below, both.clone()], &of_library);
    }
    add(&[library("a")], &of_library);
    plans
}

/// How often `snek` gave each answer, so that none is compared only where nothing happens.
type Seen = BTreeMap<&'static str, usize>;

fn name(standing: &Standing) -> &'static str {
    match standing {
        Standing::Proven(_) => "proven",
        Standing::Conditional(_) => "conditional",
        Standing::Tested(_) => "tested",
        Standing::Trial(_) => "trial",
        Standing::Unproved => "unproved",
        Standing::Answered => "answered",
        Standing::Failed { .. } => "failed",
        Standing::Unknown => "unknown",
        _ => "another",
    }
}

fn names_file(aim: &Aim) -> bool {
    matches!(
        aim.claim,
        Claim::Proven { mir: Some(_) }
            | Claim::Conditional {
                axioms: Some(_),
                ..
            }
    )
}

fn has_all(plan: &Plan, id: StepId, files: &Outputs) -> bool {
    let wanted = &plan.step(id).expect("a step").outputs;
    wanted.len() == files.len() && wanted.iter().all(|it| files.contains_key(it))
}

/// The plan with one step that no proof has, or that is one all the same.
fn spoiled(plan: &Plan, random: &mut Random) -> Plan {
    let steps: Vec<_> = plan.steps().collect();
    let (id, step) = steps[random.below(steps.len())];
    let mut step = step.clone();
    let words = [
        "--trial",
        "--no-callees",
        "--only",
        "--unproved",
        "--axiom",
        "--image",
        "--foreign-stack",
        "--trial=1",
        "-",
        "--untracked",
        "a/file",
        "",
    ];
    match random.below(9) {
        0 => step.kept = Some("/proofs/cache".to_owned()),
        1 => step.command[0] = "bash".to_owned(),
        2 => step.command.truncate(random.below(2)),
        3 => step.has_checkout ^= true,
        // Foreign code, which may have any command, such as one with the name of a step of Rattle's.
        4 => {
            step.kind = plan::Kind::Image;
            step.command[0] = "bash".to_owned();
        }
        _ => {
            let at = 2 + random.below(step.command.len().max(3) - 2);
            let at = at.min(step.command.len());
            let word = words[random.below(words.len())].to_owned();
            step.command.insert(at, word);
        }
    }
    plan.replaced(id, step)
}

/// Says to the ledger what the session was told, and compares all that both know.
fn compare(plan: &Plan, session: &Session<'_>, world: &World, aims: &[Aim], seen: &mut Seen) {
    let mut transcript = Transcript::new(plan, &toolchain());
    let mut counts = Vec::new();
    // A session never hears of a step that waits, and the ledger refuses to.
    let waits = |it: &plan::Step| {
        it.inputs
            .values()
            .any(|it| matches!(it, plan::From::Step(_)))
    };
    let early = plan.steps().find(|it| waits(it.1));
    if let Some((id, step)) = early {
        let files = step
            .outputs
            .iter()
            .map(|it| (it.clone(), simulate::file(it)));
        transcript.tells(id, &Told::Passed(files.collect()));
    }
    let keys = |id| {
        session
            .resolved(id)
            .map(|it| [it.toolchain, it.command, it.key])
    };
    for (id, ran_now, files) in &world.told {
        let told = match (ran_now, files) {
            (true, Some(files)) => Told::Passed(files.clone()),
            (true, None) => Told::Failed,
            (false, Some(files)) => Told::Found(files.clone()),
            (false, None) => continue,
        };
        transcript.asks(*id);
        transcript.tells(*id, &told);
        // A run always counts, and what the cache has only if it is whole.
        let is_whole = !matches!(&told, Told::Found(files) if !has_all(plan, *id, files));
        counts.push((*id, is_whole));
    }
    for (id, _) in plan
        .steps()
        .filter(|it| *session.state(it.0) == State::Missing)
    {
        transcript.asks(id);
        transcript.tells(id, &Told::Missing);
        counts.push((id, true));
    }
    plan.steps().for_each(|it| transcript.asks(it.0));
    // Nor does either hear of a step twice.
    if let Some((id, _)) = counts.first() {
        transcript.tells(*id, &Told::Failed);
    }
    let heard = counts.len();
    aims.iter().for_each(|it| transcript.settles(it));

    let out = snek_ledger::replay(&transcript.bytes);
    let left: &[u8] = &out;
    let mut answers = Answers { left, plan };
    assert!(early.is_none() || answers.byte() == 0);
    for (id, is_whole) in counts {
        assert!(keys(id).is_some());
        assert_eq!(answers.keys(), keys(id));
        assert_eq!(answers.byte() == 1, is_whole);
    }
    for (id, step) in plan.steps() {
        assert_eq!(answers.keys(), keys(id), "{}", step.name());
    }
    assert!(heard == 0 || answers.byte() == 0);
    for aim in aims {
        let standing = settle(session, aim);
        assert!(
            answers.agrees(&standing, names_file(aim)),
            "{standing:?} {aim:?}"
        );
        *seen.entry(name(&standing)).or_default() += 1;
    }
    assert!(answers.left.is_empty());
}

/// The plan's own aims, and others that claim more, or rest on other steps.
fn claims(plan: &Plan, others: &[StepId], random: &mut Random) -> Vec<Aim> {
    let mut aims = plan.aims().to_vec();
    let own: Vec<Claim> = aims.iter().map(|it| it.claim.clone()).collect();
    for aim in plan.aims() {
        let foreign = Vec::new();
        let axioms = None;
        let made = [
            Claim::Proven { mir: None },
            Claim::Conditional { foreign, axioms },
        ];
        for claim in own.iter().cloned().chain(made) {
            let mut lying = aim.clone();
            lying.claim = claim;
            aims.push(lying.clone());
            // One crate alone, which may have steps for its foreign code.
            let name = |id: &StepId| plan.step(*id).map(|it| &it.crate_name);
            let about = name(&lying.needs[random.below(lying.needs.len())]);
            let mut alone = lying.clone();
            alone.needs.retain(|it| name(it) == about);
            aims.push(alone);
            let at = random.below(lying.needs.len());
            match random.below(4) {
                0 => {
                    lying.needs.remove(at);
                }
                1 => lying.needs.push(others[random.below(others.len())]),
                2 => lying.needs.swap(0, at),
                _ => lying.needs.truncate(at),
            }
            aims.push(lying);
        }
    }
    aims
}

#[test]
fn both_say_the_same_of_every_run() {
    let plans = plans();
    assert!(plans.len() > 40, "{}", plans.len());
    // Steps that some plans don't have.
    let longest = plans
        .iter()
        .max_by_key(|it| it.steps().count())
        .expect("one");
    let others: Vec<StepId> = longest.steps().map(|it| it.0).collect();
    let mut random = Random(1);
    let mut seen = Seen::new();
    for plan in &plans {
        let names: Vec<String> = plan.steps().map(|it| it.1.name()).collect();
        for round in 0..12 {
            let mut world = World::default();
            let wrong = spoiled(plan, &mut random);
            let plan = if round % 2 == 0 { plan } else { &wrong };
            for _ in 0..3 {
                // Most rounds go wrong somewhere, and the next run has the cache of the one before.
                let mut some = |chance: usize| -> BTreeSet<String> {
                    let one = names[random.below(names.len())].clone();
                    let goes_wrong = round > 0 && random.below(chance) == 0;
                    goes_wrong.then_some(one).into_iter().collect()
                };
                world.failing = some(3);
                world.breaking = some(6);
                world.lacking = some(6);
                let policy = [
                    Policy::Reuse,
                    Policy::Reuse,
                    Policy::Afresh,
                    Policy::OnlyLook,
                ][random.below(4)];
                let session = world.run(plan, policy, 3, &mut random);
                let aims = claims(plan, &others, &mut random);
                compare(plan, &session, &world, &aims, &mut seen);
                if random.below(4) == 0 && !world.cache.is_empty() {
                    let lost = *world
                        .cache
                        .keys()
                        .nth(random.below(world.cache.len()))
                        .expect("one");
                    world.cache.remove(&lost);
                }
            }
        }
    }
    for name in [
        "proven",
        "conditional",
        "tested",
        "trial",
        "unproved",
        "answered",
        "failed",
        "unknown",
    ] {
        assert!(
            seen.get(name).is_some_and(|it| *it > 50),
            "{name}: {seen:?}"
        );
    }
}
