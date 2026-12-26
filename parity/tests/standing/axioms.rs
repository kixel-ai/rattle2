//! The names of the axioms that a verdict listed.

use crate::checkout::root;
use crate::crates::pick;
use crate::ledger::{Standing, settle};
use crate::plan::{Mode, Plan};
use crate::question::over;
use crate::run::World;
use crate::session::{Ended, Found, Order, Policy, Session};
use crate::simulate::{Random, file, logic, program, stacked, toolchain, tools};
use crate::spoiled::calling;
use snek::Digest;
use std::fs;

/// What `snek` shows of a program whose verdict wrote this list.
fn with_list(plan: &Plan, list: &str) -> Standing {
    let mut session = Session::new(plan, toolchain(), Policy::Reuse, 1);
    while let Some(order) = session.next() {
        match order {
            Order::Look(id, _) => session.found(id, Found::Nothing),
            Order::Run(id, _) => {
                let outputs = &plan.step(id).expect("a step").outputs;
                let made = |it: &String| {
                    let is_list = it.ends_with(".axioms");
                    let hash = if is_list {
                        Digest::of(list.as_bytes())
                    } else {
                        file(it)
                    };
                    (it.clone(), hash)
                };
                session.ended(id, Ended::Passed(outputs.iter().map(made).collect()));
            }
            _ => panic!("a new order"),
        }
    }
    settle(&session, &plan.aims()[0]).expect("valid simulated ledger")
}

fn spoiled(list: &str, random: &mut Random) -> String {
    let mut lines: Vec<String> = list.lines().take(40).map(ToOwned::to_owned).collect();
    let others = [
        "axiom ",
        "axiom, of the symbol `x`",
        "axiom a, of the symbo",
        "axiom a, of the symbol  of the symbol ",
        "axiom a, of the symbol b, of the symbol c",
        " axiom a, of the symbol b",
        "axiom é, of the symbol b",
        "axiom a\r",
        "\r",
        "",
    ];
    for _ in 0..1 + random.below(6) {
        let at = random.below(lines.len() + 1);
        if random.below(3) > 0 {
            lines.insert(at, (*pick(&others, random)).to_owned());
        } else if at < lines.len() {
            lines.remove(at);
        }
    }
    let end = ["", "\n"][random.below(2)];
    lines.join("\n") + end
}

#[test]
fn both_name_the_same_axioms() {
    let mode = Mode::Joined {
        image: file("image"),
        axioms: Some(vec!["a".to_owned()]),
    };
    let crates = stacked(&[calling(program("a"))]);
    let mut plan = Plan::new();
    plan.add(&crates, &mode, &logic(), &tools(), None)
        .expect("a plan");
    let mut random = Random(1);
    let world = World {
        toolchain: toolchain(),
        policy: Policy::Afresh,
        jobs: 1,
        cached: 2,
        failing: 1 << 20,
    };
    let mut asked = over(&plan, &world, &mut random);
    // What Rattle really writes.
    let path = root().join("rattle/native_ffi/native_ffi.verdict.axioms");
    let ours = fs::read_to_string(path).expect("the list");
    asked.names(with_list(&plan, &ours), &ours);
    let mut lists = vec![ours.clone(), String::new(), "axiom ".to_owned()];
    lists.extend((0..400).map(|_| spoiled(&ours, &mut random)));
    for list in &lists {
        asked.names(with_list(&plan, list), list);
        // One that it didn't write.
        asked.names(with_list(&plan, list), &format!("{list}\n"));
    }
    asked.names(Standing::Unknown, &ours);
    asked.compare();
}
