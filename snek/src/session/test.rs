use super::*;
use crate::ledger::{Standing, settle as settle_result};
use crate::plan::{Aim, Crate, Kind, Mode};
use crate::simulate::{Random, World, file, library, plan, program};
use alloc::collections::BTreeSet;
use std::{format, println};

fn chain() -> [Crate; 3] {
    [library("a"), library("b"), program("c")]
}

const PROVE: Mode = Mode::Prove { executable: None };

fn settle(session: &Session<'_>, aim: &Aim) -> Standing {
    settle_result(session, aim).expect("valid simulated ledger")
}

/// The names of all that a step reads, and of all that those read.
fn below(plan: &Plan, id: StepId, found: &mut BTreeSet<String>) {
    let step = plan.step(id).unwrap();
    found.insert(step.name());
    for from in step.inputs.values() {
        if let From::Step(id) = from {
            below(plan, *id, found);
        }
    }
}

#[test]
fn whatever_the_order_a_crate_is_proven_only_if_all_below_it_passed() {
    let plan = plan(&chain(), &PROVE);
    let names: Vec<_> = plan.steps().map(|it| it.1.name()).collect();
    let (mut proven, mut failed) = (0, 0);
    for seed in 0..500 {
        let mut random = Random(seed);
        let mut world = World::default();
        for _ in 0..random.below(3) {
            world
                .failing
                .insert(names[random.below(names.len())].clone());
        }
        if random.below(4) == 0 {
            world
                .breaking
                .insert(names[random.below(names.len())].clone());
        }
        // An earlier run may have come any far.
        if random.below(2) == 0 {
            world.run(&plan, Policy::Reuse, 2, &mut random);
        }
        let bad: BTreeSet<_> = world.failing.union(&world.breaking).cloned().collect();
        let policy = if random.below(3) == 0 {
            Policy::Afresh
        } else {
            Policy::Reuse
        };
        let jobs = 1 + random.below(5);
        let session = world.run(&plan, policy, jobs, &mut random);
        for aim in plan.aims() {
            let mut needed = BTreeSet::new();
            for id in &aim.needs {
                below(&plan, *id, &mut needed);
            }
            let standing = settle(&session, aim);
            let is_proven = matches!(standing, Standing::Proven(_));
            assert_eq!(
                is_proven,
                needed.is_disjoint(&bad),
                "{seed}: {}: {standing:?}",
                aim.folder
            );
            assert_eq!(is_proven, standing.is_good());
            if is_proven {
                proven += 1;
            } else {
                failed += 1;
            }
        }
        // What doesn't need a step that failed still runs.
        for (id, step) in plan.steps() {
            let mut needed = BTreeSet::new();
            below(&plan, id, &mut needed);
            needed.remove(&step.name());
            assert_eq!(
                *session.state(id) == State::Blocked,
                !needed.is_disjoint(&bad),
                "{}",
                step.name()
            );
        }
    }
    println!("{proven} proven, {failed} not");
    assert!(proven > 300 && failed > 300);
}

#[test]
fn a_second_run_does_nothing() {
    let plan = plan(&chain(), &PROVE);
    let mut world = World::default();
    let first = world.standings(&plan, Policy::Reuse);
    assert_eq!(world.ran.len(), plan.steps().count());
    let again = world.standings(&plan, Policy::Reuse);
    assert!(world.ran.is_empty());
    assert_eq!(first, again);
    world.standings(&plan, Policy::Afresh);
    assert_eq!(world.ran.len(), plan.steps().count());
}

#[test]
fn rerun_forces_only_the_requested_step_after_dependencies() {
    let plan = plan(&chain(), &PROVE);
    let digest = |byte| Digest::of(&[byte]);
    let toolchain = Toolchain {
        compiler: digest(b'c'),
        stdlib: "stdlib".to_owned(),
        checkout: "checkout".to_owned(),
        worker: digest(b'w'),
        image_tools: digest(b'i'),
        sandbox: digest(b's'),
    };
    let mut session = Session::new(&plan, toolchain, Policy::Reuse, 1);
    let final_id = plan.steps().last().unwrap().0;
    session.rerun(final_id);
    assert!(!session.is_reusable(final_id));
    assert_ne!(
        session.next().map(|it| match it {
            Order::Look(id, _) | Order::Run(id, _) => id,
        }),
        Some(final_id)
    );
}

#[test]
fn an_edit_runs_what_it_can_change() {
    let mut world = World::default();
    let ran = |world: &mut World, crates: &[Crate]| -> BTreeSet<String> {
        world.standings(&plan(crates, &PROVE), Policy::Reuse);
        world.ran.iter().cloned().collect()
    };
    let list = |it: &str| {
        it.split_whitespace()
            .map(ToOwned::to_owned)
            .collect::<BTreeSet<_>>()
    };
    ran(&mut world, &chain());

    let mut proof = chain();
    proof[0]
        .files
        .insert("proofs/lib/f.antt".to_owned(), file("another"));
    assert_eq!(ran(&mut world, &proof), list("a.theorem a.typing c.mir"));

    let mut contract = chain();
    contract[1]
        .files
        .insert("specs/Spec.antt".to_owned(), file("another"));
    let expected = list("b.contracts b.theorem b.typing c.theorem c.mir");
    assert_eq!(ran(&mut world, &contract), expected);

    // Of a comment, only those that read the file itself run again.
    let mut comment = chain();
    comment[0]
        .files
        .insert("src/inner.rt".to_owned(), file("comment"));
    world
        .comments
        .insert(file("comment"), file("a/src/inner.rt"));
    assert_eq!(
        ran(&mut world, &comment),
        list("a.interface a.bodies a.contracts a.theorem")
    );
}

#[test]
fn what_others_wait_for_starts_first() {
    let plan = plan(&chain(), &PROVE);
    let mut world = World::default();
    world.run(&plan, Policy::Reuse, 1, &mut Random(1));
    let first = |name: &str| world.ran.iter().position(|it| it == name).unwrap();
    assert!(first("b.contracts") < first("a.theorem"));
    assert!(first("c.bodies") < first("a.contracts"));
}

#[test]
fn a_damaged_entry_is_none() {
    let plan = plan(&[library("a")], &PROVE);
    for found in [
        Found::Damaged("cut".to_owned()),
        Found::Whole(Outputs::new()),
    ] {
        let toolchain = crate::simulate::toolchain();
        let mut session = Session::new(&plan, toolchain.clone(), Policy::Reuse, 1);
        let Some(Order::Look(id, _)) = session.next() else {
            panic!("it looks first")
        };
        session.found(id, found.clone());
        assert!(session.damage(id).is_some() && session.outputs(id).is_none());
        let runs = core::iter::from_fn(|| session.next()).find(|it| matches!(it, Order::Run(..)));
        assert!(matches!(runs, Some(Order::Run(it, _)) if it == id));
        // A step that says that it passed, and lacks an output, didn't.
        session.ended(id, Ended::Passed(Outputs::new()));
        assert!(matches!(session.state(id), State::Broken(_)));

        let mut session = Session::new(&plan, toolchain, Policy::OnlyLook, 1);
        while let Some(order) = session.next() {
            let Order::Look(id, _) = order else {
                panic!("it only looks")
            };
            session.found(id, found.clone());
        }
        assert_eq!(settle(&session, &plan.aims()[0]), Standing::Unknown);
    }
}

#[test]
fn all_that_a_step_can_see_is_in_its_key() {
    let plan = plan(&chain(), &PROVE);
    let id = plan
        .steps()
        .find(|it| it.1.kind == Kind::Theorem)
        .unwrap()
        .0;
    let step = plan.step(id).unwrap();
    let inputs = Outputs::from([("/a".to_owned(), file("a")), ("/b".to_owned(), file("b"))]);
    let toolchain = crate::simulate::toolchain();
    let key = |toolchain: &Toolchain, step: &Step, inputs: &Outputs| {
        resolve(toolchain, step, inputs.clone()).key
    };
    let mut keys = BTreeSet::from([key(&toolchain, step, &inputs)]);
    let mut is_new = |toolchain: &Toolchain, step: &Step, inputs: &Outputs| {
        assert!(keys.insert(key(toolchain, step, inputs)))
    };

    let mut other = toolchain.clone();
    other.compiler = file("other");
    is_new(&other, step, &inputs);
    let mut other = toolchain.clone();
    other.stdlib.push('x');
    is_new(&other, step, &inputs);
    let mut other = toolchain.clone();
    other.sandbox = file("other");
    is_new(&other, step, &inputs);
    let mut seeing = step.clone();
    seeing.has_checkout = true;
    is_new(&toolchain, &seeing, &inputs);
    let mut other = toolchain.clone();
    other.checkout.push('x');
    is_new(&other, &seeing, &inputs);

    let mut other = step.clone();
    let word = other.command.pop().unwrap();
    is_new(&toolchain, &other, &inputs);
    other.outputs.push(word);
    is_new(&toolchain, &other, &inputs);
    let mut other = inputs.clone();
    other.insert("/a".to_owned(), file("c"));
    is_new(&toolchain, step, &other);
    let swapped = Outputs::from([("/a".to_owned(), file("b")), ("/b".to_owned(), file("a"))]);
    is_new(&toolchain, step, &swapped);
    other.remove("/a");
    is_new(&toolchain, step, &other);
}

#[test]
fn what_runs_stays_within_the_budget() {
    let crates: Vec<_> = (0..12).map(|it| library(&format!("c{it}"))).collect();
    let mut plan = Plan::new();
    for it in crates {
        let (logic, tools) = (crate::simulate::logic(), crate::simulate::tools());
        plan.add(&[it], &PROVE, &logic, &tools, None).unwrap();
    }
    let weight = |step: &Step| if step.kind == Kind::Theorem { 4 } else { 1 };
    for (budget, light, heavy) in [(20, 20, 5), (7, 7, 1), (3, 3, 1), (1, 1, 1)] {
        let mut random = Random(1);
        let toolchain = crate::simulate::toolchain();
        let mut session = Session::weighted(&plan, toolchain, Policy::Afresh, budget, weight);
        let mut running: Vec<StepId> = Vec::new();
        let (mut most, mut heaviest) = (0, 0);
        loop {
            while let Some(order) = session.next() {
                let Order::Run(id, _) = order else { panic!() };
                running.push(id);
            }
            if running.is_empty() {
                break;
            }
            let weights = running.iter().map(|it| weight(plan.step(*it).unwrap()));
            let total: usize = weights.clone().sum();
            // One that is over it by itself runs alone.
            assert!(total <= budget || running.len() == 1, "{total} of {budget}");
            most = most.max(running.len());
            heaviest = heaviest.max(weights.filter(|it| *it == 4).count());
            let id = running.swap_remove(random.below(running.len()));
            let outputs = plan.step(id).unwrap().outputs.iter();
            let outputs = outputs.map(|it| (it.clone(), file(it))).collect();
            session.ended(id, Ended::Passed(outputs));
        }
        assert_eq!(most, light, "{budget}");
        assert!((1..=heavy).contains(&heaviest), "{heaviest} of {heavy}");
        assert!(
            plan.steps()
                .all(|it| matches!(session.state(it.0), State::Passed(_)))
        );
    }
}

/// 500 crates, each on up to three before it. A look at every step for each order would take minutes.
#[test]
fn a_large_plan_runs_to_its_end() {
    let mut random = Random(1);
    let mut plan = Plan::new();
    let mut all: Vec<(Crate, BTreeSet<usize>)> = Vec::new();
    for at in 0..500_usize {
        let mut used = BTreeSet::new();
        for _ in 0..random.below(4).min(at) {
            let dep = at - 1 - random.below(at.min(60));
            used.extend(all[dep].1.iter().copied().chain([dep]));
        }
        let mut own = library(&format!("c{at}"));
        own.below = used.iter().map(|it| format!("c{it}")).collect();
        let crates = used.iter().map(|it| all[*it].0.clone());
        let crates: Vec<_> = crates.chain([own.clone()]).collect();
        let (logic, tools) = (crate::simulate::logic(), crate::simulate::tools());
        for mode in [&PROVE, &Mode::Tests] {
            plan.add(&crates, mode, &logic, &tools, None).unwrap();
        }
        all.push((own, used));
    }
    let start = std::time::Instant::now();
    let mut world = World::default();
    let count = plan.steps().count();
    let edges = plan.steps().flat_map(|it| it.1.inputs.values());
    let edges = edges.filter(|it| matches!(it, From::Step(_))).count();
    world.run(&plan, Policy::Reuse, 4, &mut random);
    assert_eq!(world.ran.len(), count);
    let cold = start.elapsed();
    world.run(&plan, Policy::OnlyLook, 4, &mut random);
    assert_eq!(world.told.len(), count);
    let warm = start.elapsed() - cold;
    println!("{count} steps, {edges} inputs from others: cold {cold:?}, then warm {warm:?}");
}
