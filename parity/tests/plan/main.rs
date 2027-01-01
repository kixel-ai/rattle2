//! Compares what `rattle/snek_plan` says of a claim about some crates with what `snek` says of it.
//!
//! `snek` trusts its own plan, and the Rattle checks it. So the two agree, but that the Rattle says `proven` only of a plan that is
//! the one that `snek` makes for these crates as they are now. That is asked here by making it again.

extern crate alloc;

// `simulate.rs` finds these in `snek`, whose tests it belongs to.
use snek::{Digest, answers, ledger, plan, session};

mod crates;
#[path = "../../../snek/src/simulate.rs"]
#[allow(dead_code, reason = "`snek`'s own tests use the rest")]
mod simulate;
#[path = "../ledger/transcript.rs"]
#[allow(dead_code, reason = "the ledger's test uses the rest")]
mod transcript;

use crates::{
    Subject, both, diagnosed, full, made_again, pick, proving, rests_on_these, spoiled_aim,
    spoiled_plan, spoiled_subject, subject, tells,
};
use ledger::{Standing, settle};
use plan::{Aim, Claim, Crate, Level, Mode, Plan};
use session::Policy;
use simulate::{Random, World, file, foreign, library, program, stacked, toolchain, tools};
use std::collections::{BTreeMap, BTreeSet};
use transcript::{Answers, Told, Transcript};

const PROVE: Mode = Mode::Prove { executable: None };

/// A plan and the crates that it was made for.
struct Planned {
    plan: Plan,
    crates: Vec<Crate>,
    /// How many of its first claims are about the same crates before an edit.
    older: usize,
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
    let chains = chains.map(|it| stacked(&it));
    for crates in &chains {
        let all = modes
            .iter()
            .flat_map(|mode| diagnosed(mode).map(move |it| (mode, it)));
        for (mode, (notes, no_fallback)) in all {
            let mut plan = Plan::new().o3_options(notes, no_fallback);
            let made = plan.add(
                crates,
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
    for crates in chains {
        let mut plan = Plan::new().for_hosted(true);
        let made = plan.add(&crates, &Mode::Tests, &simulate::logic(), &tools(), None);
        if made.is_ok() {
            plans.push(Planned {
                plan,
                crates,
                older: 0,
            });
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

/// One question, by what was spoiled for it.
struct Asked {
    what: &'static str,
    aim: Aim,
    of: Subject,
}

/// How often both said `proven`, and how often only `snek` did, of each thing that was spoiled.
type Seen = BTreeMap<&'static str, [usize; 2]>;

/// Gives how many claims about what ran it took and refused.
fn compare(
    plan: &Plan,
    world: &mut World,
    asked: &[Asked],
    random: &mut Random,
    seen: &mut Seen,
) -> [usize; 2] {
    let mut ran = [0; 2];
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
        let settled = settle(&session, &it.aim);
        let is_ran = matches!(it.aim.claim, Claim::Tested { .. } | Claim::Answered { .. });
        // Each may refuse more of these than the other, but never the plan as it is. What it takes is always of these crates.
        if is_ran && settled.as_ref().map_or(true, Standing::is_good) {
            let is_taken = answers.is_good();
            assert!(is_taken || it.what != "nothing", "{:?}", it.aim);
            let is_theirs = rests_on_these(plan, &it.aim, &it.of);
            assert!(!is_taken || is_theirs, "{}: {:?}", it.what, it.aim);
            ran[usize::from(!is_taken)] += 1;
            continue;
        }
        let standing = settled.unwrap_or_else(|_| Standing::rejected());
        let is_proven = matches!(standing, Standing::Proven(_));
        let is_refused = is_proven && made_again(plan, &it.aim, &it.of, &proving(&it.of)).is_none();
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
    ran
}

#[test]
fn arena_cannot_be_a_user_crate_even_when_the_plan_matches() {
    let mut plan = Plan::new();
    let crates = [library("guest")];
    plan.add(&crates, &PROVE, &simulate::logic(), &tools(), None)
        .unwrap();
    let aim = &plan.aims()[0];
    let mut world = World::default();
    let session = world.run(&plan, Policy::Afresh, 1, &mut Random(1));
    let proven = settle(&session, aim).unwrap();
    assert!(matches!(proven, Standing::Proven(_)));
    let mut transcript = Transcript::new(&plan, &toolchain());
    for (id, _, outputs) in &world.told {
        transcript.tells(*id, &Told::Passed(outputs.clone().unwrap()));
    }
    transcript.bytes.push(6);
    tells(&mut transcript, &subject(&crates, aim));
    transcript.aim(aim);
    let check = |bytes: &[u8], expected: &Standing| {
        let out = snek_plan::replay(bytes);
        let mut answers = Answers {
            left: &out,
            plan: &plan,
        };
        for _ in &world.told {
            assert_eq!(answers.byte(), 1);
        }
        assert!(answers.agrees(expected, false));
        assert!(answers.left.is_empty());
    };
    check(&transcript.bytes, &proven);
    // Rename the crate in both the claim and every command and path, preserving length prefixes.
    for start in 0..transcript.bytes.len() {
        if transcript.bytes[start..].starts_with(b"guest") {
            transcript.bytes[start..start + 5].copy_from_slice(b"arena");
        }
    }
    check(&transcript.bytes, &Standing::rejected());
}

#[test]
fn proven_is_said_only_of_the_plan_for_these_crates() {
    let plans = plans();
    let mut random = Random(1);
    let mut seen = Seen::new();
    let mut ran = [0; 2];
    for it in &plans {
        let own = |plan: &Plan, what| {
            let aims = plan.aims().iter().enumerate();
            let own = aims.map(|(at, aim)| Asked {
                what: if at < it.older { "older crates" } else { what },
                aim: aim.clone(),
                of: subject(&it.crates, aim),
            });
            own.collect::<Vec<_>>()
        };
        // As it is, all that `snek` proves is proven.
        let mut asked = own(&it.plan, "nothing");
        for aim in it.plan.aims() {
            let of = subject(&it.crates, aim);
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
        let mut count = |it: [usize; 2]| {
            ran[0] += it[0];
            ran[1] += it[1];
        };
        count(compare(
            &it.plan,
            &mut World::default(),
            &asked,
            &mut random,
            &mut seen,
        ));
        for round in 0..40 {
            let (what, plan) = spoiled_plan(&it.plan, &mut random);
            let mut world = World::default();
            if round % 8 == 0 {
                let steps: Vec<_> = plan.steps().map(|it| it.1.name()).collect();
                world.failing = BTreeSet::from([pick(&steps, &mut random).clone()]);
            }
            count(compare(
                &plan,
                &mut world,
                &own(&plan, what),
                &mut random,
                &mut seen,
            ));
        }
    }
    assert!(ran[0] > 10 && ran[1] > 10, "{ran:?}");
    let nothing = seen.remove("nothing").expect("the plans as they are");
    assert!(nothing[0] > 10 && nothing[1] == 0, "{nothing:?}");
    // The ledger refuses a claim that rests on a step with another's output, before the plan checker can. The claims of the same plan
    // that don't rest on it stay proven.
    let others = seen.remove("another step's output").unwrap_or_default();
    assert_eq!(others[1], 0, "{others:?}");
    // Each other damaged claim that still settles as proven is rejected by the plan checker.
    let deciding = seen.iter().filter(|it| it.1[1] > 0);
    let deciding: BTreeSet<_> = deciding.map(|it| *it.0).collect();
    let never: Vec<_> = seen.keys().filter(|it| !deciding.contains(*it)).collect();
    assert!(never.is_empty(), "{seen:?}");
    assert_eq!(deciding.len(), 26, "{seen:?}");
}

/// The ledger takes the words of a proof in any order, and the plan's own check takes only those of a plan that `snek` makes.
#[test]
fn diagnostics_are_taken_only_as_a_plan_has_them() {
    let crates = stacked(&[library("a"), program("b")]);
    let fast = Mode::Prove {
        executable: Some(Level::O3),
    };
    let flags = |words: &[&str]| -> Vec<String> { words.iter().map(|&it| it.into()).collect() };
    let whole = "--whole-program";
    let mut random = Random(1);
    let mut asks = |made: (bool, bool), command: Option<&[&str]>| {
        let mut plan = Plan::new().o3_options(made.0, made.1);
        let added = plan.add(&crates, &fast, &simulate::logic(), &tools(), None);
        added.expect("a plan");
        if let Some(command) = command {
            let (id, step) = plan
                .steps()
                .find(|it| it.1.command.iter().any(|it| it == whole))
                .expect("the executable's step");
            let mut step = step.clone();
            let is_ours = |it: &String| it == whole || it == "--notes" || it == "--no-fallback";
            let at = step.command.iter().position(is_ours).expect("a flag");
            step.command.retain(|it| !is_ours(it));
            step.command.splice(at..at, flags(command));
            plan = plan.replaced(id, step);
        }
        let aim = plan.aims().last().expect("the program's claim").clone();
        let of = subject(&crates, &aim);
        let asked = [Asked {
            what: "it",
            aim,
            of,
        }];
        let mut seen = Seen::new();
        let mut world = World::default();
        compare(&plan, &mut world, &asked, &mut random, &mut seen);
        seen["it"]
    };
    for made in diagnosed(&fast) {
        assert_eq!(asks(made, None), [1, 0], "{made:?}");
    }
    let refused: [&[&str]; 6] = [
        &[whole, "--no-fallback", "--notes"],
        &["--notes", whole],
        &[whole, "--notes", "--notes"],
        &[whole, "--no-fallback", "--no-fallback"],
        &[whole, "--notes", "--mir"],
        &[whole, whole],
    ];
    for words in refused {
        assert_eq!(asks((false, false), Some(words)), [0, 1], "{words:?}");
    }
}

/// Each step still has the inputs and outputs that lead from the proof to the report, and passes. Only what it runs is a lie.
#[test]
fn no_step_of_a_tested_claim_can_run_something_else() {
    let crates = stacked(&[library("a"), library("b")]);
    for is_hosted in [false, true] {
        let mut whole = Plan::new().for_hosted(is_hosted);
        whole
            .add(&crates, &Mode::Tests, &simulate::logic(), &tools(), None)
            .expect("a plan");
        let is_taken = |plan: &Plan| {
            let mut world = World::default();
            world.run(plan, Policy::Afresh, 3, &mut Random(1));
            let mut transcript = Transcript::new(plan, &toolchain());
            for (id, _, files) in &world.told {
                let files = files.clone().expect("all pass");
                transcript.tells(*id, &Told::Passed(files));
            }
            let aim = plan.aims().last().expect("a claim");
            transcript.bytes.push(6);
            tells(&mut transcript, &subject(&crates, aim));
            transcript.aim(aim);
            let out = snek_plan::replay(&transcript.bytes);
            let left: &[u8] = &out;
            let mut answers = Answers { left, plan };
            for _ in &world.told {
                assert_eq!(answers.byte(), 1);
            }
            answers.is_good()
        };
        assert!(is_taken(&whole));
        let mut count = 0;
        for (id, step) in whole.steps() {
            // Which programs join and print is up to the plan.
            if ["proofs/join", "proofs/mirtext"].contains(&step.outputs[0].as_str()) {
                continue;
            }
            count += 1;
            let other = ("proofs/.other".to_owned(), plan::From::File(file("other")));
            let mut copied = step.clone();
            copied.command = ["copy-helper", &other.0].map(str::to_owned).into();
            copied.inputs.extend([other.clone()]);
            let mut more = step.clone();
            more.inputs.extend([other]);
            let mut another = step.clone();
            another.command.push("another".to_owned());
            for it in [copied, more, another] {
                let name = it.name();
                assert!(!is_taken(&whole.replaced(id, it)), "{name}");
            }
        }
        assert_eq!(count, if is_hosted { 21 } else { 16 });
    }
}
