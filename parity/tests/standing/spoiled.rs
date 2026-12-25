//! Plans of proofs that take axioms, and what isn't one of these crates in their role.

use crate::crates::{both, full, spoiled_aim, spoiled_plan, spoiled_subject, subject};
use crate::ledger::Standing;
use crate::plan::{Aim, Claim, Crate, Mode, Plan};
use crate::question::over;
use crate::run::World;
use crate::session::Policy;
use crate::simulate::{Random, file, foreign, library, logic, program, stacked, toolchain, tools};
use snek::explain::Was;
use std::collections::BTreeMap;

const PROVE: Mode = Mode::Prove { executable: None };

/// A crate that calls foreign functions.
pub fn calling(mut it: Crate) -> Crate {
    it.is_foreign = true;
    it
}

/// Crates of which some call foreign code, each after those that it uses.
pub fn chains() -> Vec<Vec<Crate>> {
    let chains = [
        vec![calling(program("a"))],
        vec![calling(library("a")), library("b")],
        vec![library("a"), calling(both("b"))],
        vec![calling(full(library("a"))), library("b"), program("c")],
        vec![calling(library("a")), calling(both("b"))],
        // Nothing has to be foreign for a program to be linked with some.
        vec![library("a"), program("b")],
    ];
    chains.map(|it| stacked(&it)).into()
}

/// Every mode whose proof may take axioms.
pub fn modes() -> Vec<Mode> {
    let image = file("image");
    let joined = |axioms: &[&str]| Mode::Joined {
        image,
        axioms: Some(axioms.iter().map(|it| (*it).to_owned()).collect()),
    };
    let mut unlisted = foreign();
    unlisted.axioms.1 = None;
    vec![
        PROVE,
        Mode::Linked(foreign()),
        Mode::Linked(unlisted),
        joined(&["a"]),
        joined(&["a::f", "b"]),
        joined(&[]),
    ]
}

/// The part that whoever asks for this has to name, for a claim that names a list of axioms.
pub fn role<'a>(mode: &'a Mode, aim: &Aim) -> Option<&'a Mode> {
    let is_listed = matches!(
        aim.claim,
        Claim::Conditional {
            axioms: Some(_),
            ..
        }
    );
    is_listed.then_some(mode)
}

/// Another image, or other foreign code around the same program.
fn spoiled_role(mode: &Mode, random: &mut Random) -> (&'static str, Mode) {
    let mut mode = mode.clone();
    let what = match &mut mode {
        Mode::Linked(it) => match random.below(8) {
            0 => {
                it.image.push('x');
                "another script"
            }
            1 => {
                it.sources.insert("image.sh".to_owned(), file("edited"));
                "an edited source"
            }
            2 => {
                it.sources.insert("native/tcp.c".to_owned(), file("tcp"));
                "a new source"
            }
            3 => {
                it.sources.pop_last();
                "a deleted source"
            }
            4 => {
                it.axioms.0.push('x');
                "another path of the list"
            }
            5 => {
                it.axioms.1 = it.axioms.1.xor(Some(file("axioms")));
                "a list that is there, or isn't"
            }
            6 => {
                it.stack += 4096;
                "another stack"
            }
            _ => {
                mode = Mode::Joined {
                    image: file("image"),
                    axioms: Some(vec!["a".to_owned()]),
                };
                "an image of others"
            }
        },
        Mode::Joined {
            image,
            axioms: Some(list),
        } => match random.below(4) {
            0 => {
                *image = file("another");
                "another image"
            }
            1 => {
                list.push("c".to_owned());
                "one more axiom"
            }
            2 if !list.is_empty() => {
                list.pop();
                "an axiom less"
            }
            _ => {
                mode = Mode::Linked(foreign());
                "foreign code of its own"
            }
        },
        _ => {
            mode = Mode::Linked(foreign());
            "a program's part"
        }
    };
    (what, mode)
}

fn passing(policy: Policy) -> World {
    World {
        toolchain: toolchain(),
        policy,
        jobs: 3,
        cached: 1 << 20,
        failing: 1 << 20,
    }
}

/// How often the Rattle took a plan that `snek` calls conditional, and how often it refused one.
type Seen = BTreeMap<&'static str, [usize; 2]>;

#[test]
fn conditional_is_said_only_of_the_plan_for_these_crates() {
    let mut random = Random(1);
    let mut seen = Seen::new();
    for crates in chains() {
        for mode in modes() {
            let mut plan = Plan::new();
            if plan.add(&crates, &mode, &logic(), &tools(), None).is_err() {
                continue;
            }
            for round in 0..30 {
                let (what, plan) = match round {
                    0 => ("nothing", plan.clone()),
                    _ => spoiled_plan(&plan, &mut random),
                };
                let mut asked = over(&plan, &passing(Policy::Afresh), &mut random);
                for aim in plan.aims() {
                    let (of, own) = (subject(&crates, aim), role(&mode, aim));
                    let mut ask = |what, aim: &Aim, of: &_, role: Option<&Mode>| {
                        // An earlier run that proved all of it changes nothing.
                        let last = asked.records(aim, Was::Proven, &[], None, true);
                        asked.looks(aim, of, role, Some(&last));
                        let is_right = asked.settles(aim, of, role);
                        if matches!(asked.settled(aim), Standing::Conditional(_)) {
                            seen.entry(what).or_default()[usize::from(!is_right)] += 1;
                        }
                    };
                    ask(what, aim, &of, own);
                    if round > 0 {
                        continue;
                    }
                    for _ in 0..40 {
                        let (what, other) = spoiled_subject(&of, &mut random);
                        ask(what, aim, &other, own);
                        let (what, other) = spoiled_aim(&plan, aim, &mut random);
                        ask(what, &other, &of, own);
                        let (what, other) = spoiled_role(&mode, &mut random);
                        ask(what, aim, &of, Some(&other));
                    }
                    ask("no part", aim, &of, None);
                }
                asked.compare();
            }
        }
    }
    let nothing = seen.remove("nothing").expect("the plans as they are");
    assert!(nothing[0] > 0 && nothing[1] == 0, "{nothing:?}");
    // Each decides something.
    let never = seen.iter().filter(|it| it.1[1] == 0).map(|it| *it.0);
    let never: Vec<_> = never.collect();
    assert_eq!(never, [""; 0], "{seen:?}");
}
