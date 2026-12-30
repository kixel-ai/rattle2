//! Runs after edits, of which each leaves a record for the next.

use crate::crates::{pick, subject};
use crate::plan::{Crate, Mode, Plan};
use crate::question::over;
use crate::run::World;
use crate::session::Policy;
use crate::simulate::{Random, file, logic, printing, toolchain, tools};
use crate::spoiled::{chains, modes, role};
use snek::explain::{Record, Was};
use std::collections::{BTreeMap, BTreeSet};

/// A record that no run left like that.
fn damaged(it: &Record, random: &mut Random) -> Record {
    let mut it = it.clone();
    let count = it.steps.len();
    match random.below(8) {
        0 => {
            let all = [
                Was::Proven,
                Was::Conditional,
                Was::Tested,
                Was::Trial,
                Was::Failed,
            ];
            it.was = *pick(&all, random);
        }
        1 => it.steps.clear(),
        _ if count == 0 => {}
        2 => {
            it.steps.remove(random.below(count));
        }
        3 => it.steps[random.below(count)].name.push('x'),
        4 => it.steps[random.below(count)].has_failed ^= true,
        5 => it.steps[random.below(count)].key = file("key"),
        6 => {
            let step = &mut it.steps[random.below(count)];
            step.toolchain = file("toolchain");
            step.command = file("command");
        }
        _ => {
            let inputs = &mut it.steps[random.below(count)].inputs;
            inputs.pop_first();
            inputs.insert("/was/there".to_owned(), file("it"));
        }
    }
    it
}

fn edit(crates: &mut [Crate], random: &mut Random) {
    let at = random.below(crates.len());
    let files = &mut crates[at].files;
    let paths: Vec<_> = files.keys().cloned().collect();
    let path = pick(&paths, random).clone();
    match random.below(4) {
        0 if !path.starts_with("src/") => {
            files.remove(&path);
        }
        1 => {
            files.insert("src/new.rt".to_owned(), file("new"));
        }
        _ => {
            // One of few, so that an edit is undone now and then.
            files.insert(path, file(["edited", "again"][random.below(2)]));
        }
    }
}

/// Every mode that `snek` keeps records of, and some whose claims it shows alone.
fn all() -> Vec<Mode> {
    let trial = |only: &[&str]| Mode::Trial {
        only: only.iter().map(|it| (*it).to_owned()).collect(),
    };
    let mut modes = modes();
    modes.extend([Mode::Tests, Mode::Unproved, trial(&[]), trial(&["f"])]);
    modes
}

#[test]
fn both_say_the_same_of_each_run_and_of_the_last_one() {
    let mut random = Random(1);
    let mut seen = BTreeSet::new();
    for crates in chains() {
        for mode in all() {
            let mut crates = crates.clone();
            let mut last: BTreeMap<String, Record> = BTreeMap::new();
            for _ in 0..16 {
                if random.below(2) == 0 {
                    edit(&mut crates, &mut random);
                }
                // The harness of a crate's tests is built from its MIR on hosts that Rattle's own backend can't run on.
                let is_hosted = mode == Mode::Tests && random.below(2) == 0;
                let mut plan = Plan::new().for_hosted(is_hosted);
                if plan
                    .add(&crates, &mode, &logic(), &tools(), Some(&printing()))
                    .is_err()
                {
                    break;
                }
                let mut toolchain = toolchain();
                if random.below(6) == 0 {
                    toolchain.sandbox = file("another sandbox");
                }
                let policies = [Policy::Reuse, Policy::Afresh, Policy::OnlyLook];
                let policy = *pick(&policies, &mut random);
                let world = World {
                    toolchain,
                    policy,
                    jobs: 1 + random.below(5),
                    cached: [1, 2, 6][random.below(3)],
                    failing: [4, 100][random.below(2)],
                };
                let mut asked = over(&plan, &world, &mut random);
                for aim in plan.aims() {
                    let (of, own) = (subject(&crates, aim), role(&mode, aim));
                    asked.settles(aim, &of, own);
                    asked.looks(aim, &of, own, None);
                    let before = last.get(&aim.folder).cloned();
                    if let Some(before) = &before {
                        asked.looks(aim, &of, own, Some(before));
                        asked.looks(aim, &of, own, Some(&damaged(before, &mut random)));
                        let shown = format!("{:?}", asked.known(aim, Some(before)));
                        seen.insert(shown.split(['(', ' ']).next().expect("a word").to_owned());
                    }
                    let Some(was) = asked.settled(aim).was() else {
                        continue;
                    };
                    let is_afresh = policy == Policy::Afresh;
                    let only = ["f".to_owned()];
                    let only = &only[..random.below(2)];
                    let made = asked.records(aim, was, only, before.as_ref(), is_afresh);
                    for step in &made.steps {
                        let why = format!("{:?}", step.why);
                        seen.insert(why.split(' ').next().expect("a word").to_owned());
                    }
                    last.insert(aim.folder.clone(), made);
                }
                asked.compare();
            }
        }
    }
    let wanted = [
        "Absent",
        "Answered",
        "Asked",
        "Changed",
        "Conditional",
        "Damaged",
        "Failed",
        "New",
        "Proven",
        "Reused",
        "Stale",
        "Tested",
        "Trial",
        "Unknown",
        "Unproved",
    ];
    assert!(seen.iter().eq(wanted), "{seen:?}");
}
