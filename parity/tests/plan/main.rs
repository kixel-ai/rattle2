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
    Subject, both, full, made_again, pick, proving, rests_on_these, spoiled_aim, spoiled_plan,
    spoiled_subject, subject, tells,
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
    // Each damaged claim that still settles as proven is rejected by the plan checker. A changed
    // step output fails the ledger before the plan checker can make a claim about it.
    let deciding = seen.iter().filter(|it| it.1[1] > 0);
    let deciding: BTreeSet<_> = deciding.map(|it| *it.0).collect();
    let never: Vec<_> = seen.keys().filter(|it| !deciding.contains(*it)).collect();
    assert!(!seen.contains_key("another step's output"), "{seen:?}");
    assert!(never.is_empty(), "{seen:?}");
    assert_eq!(deciding.len(), 26, "{seen:?}");
}
