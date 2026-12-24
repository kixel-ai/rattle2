use super::*;
use crate::ledger::{Standing, settle};
use crate::plan::{Crate, Kind, Mode};
use crate::simulate::{Random, World, file, library, plan, program};
use alloc::collections::BTreeSet;
use std::println;

fn chain() -> [Crate; 3] {
    [library("a"), library("b"), program("c")]
}

const PROVE: Mode = Mode::Prove { executable: false };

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
