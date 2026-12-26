//! A planner that lies. What the runner asks about comes from the files that it read, by [`seen`], and only the plan from the planner.
//! So a plan of anything else shows nothing, though each of its steps passes.

use crate::crates::subject;
use crate::plan::{Crate, Kind, Mode, Plan};
use crate::question::{Question, over};
use crate::run::World;
use crate::session::{Policy, State};
use crate::simulate::{Random, file, foreign, logic, stacked, toolchain, tools};
use crate::sources::{Files, seen};
use crate::spoiled::role;

const PROVE: Mode = Mode::Prove { executable: None };

/// A library that is a program too, and a program that uses it, as they are on the disk.
fn crates(inner: &str) -> Vec<Crate> {
    let of = |folder: &str, files: &[(&str, &str)]| {
        let files = files.iter().map(|it| (it.0.to_owned(), it.1.into()));
        seen(folder, &files.collect::<Files>())
    };
    let low = [
        ("src/lib.rt", "pub mod inner;"),
        ("src/inner.rt", inner),
        ("src/main.rt", "mod inner;\nmod cases;"),
        ("src/cases.rt", "// Not the library's."),
        ("specs/Lib.antt", "-- specs"),
        ("proofs/Lib.antt", "-- proofs"),
    ];
    let top = [
        ("src/main.rt", "mod own;"),
        ("src/own.rt", "fn g() {}"),
        ("proofs/Lib.antt", "-- proofs"),
    ];
    stacked(&[of("rattle/low", &low), of("rattle/top", &top)])
}

fn planned(crates: &[Crate], mode: &Mode) -> Plan {
    let mut plan = Plan::new();
    plan.add(crates, mode, &logic(), &tools(), None)
        .expect("a plan");
    plan
}

fn run(plan: &Plan, seed: u64) -> Question<'_> {
    let world = World {
        toolchain: toolchain(),
        policy: Policy::Afresh,
        jobs: 3,
        cached: 1 << 20,
        failing: 1 << 20,
    };
    over(plan, &world, &mut Random(seed))
}

/// How to run this plan so that all of its steps pass. Else the outputs of some are damaged.
fn passing(plan: &Plan) -> u64 {
    let aim = plan.aims().last().expect("a claim");
    let mut seeds = (0..1000).filter(|it| run(plan, *it).settled(aim).is_good());
    seeds.next().expect("a run where all passes")
}

/// What the Rattle says of the last claim of this plan, given the crates on the disk.
fn verdict(plan: &Plan, disk: &[Crate], mode: &Mode) -> String {
    let aim = plan.aims().last().expect("a claim");
    run(plan, passing(plan)).verdict(aim, &subject(disk, aim), role(mode, aim))
}

#[test]
fn an_honest_plan_is_believed() {
    let disk = crates("fn f() {}");
    // The runner marks these itself.
    let marks: Vec<_> = disk[0].of_program.iter().collect();
    assert_eq!(marks, ["src/cases.rt", "src/main.rt"]);
    let said = verdict(&planned(&disk, &PROVE), &disk, &PROVE);
    assert!(said.starts_with("proven"), "{said}");

    let (disk, mode) = (crates("extern \"C\" {}"), Mode::Linked(foreign()));
    let said = verdict(&planned(&disk, &mode), &disk, &mode);
    assert!(said.starts_with("conditional [\"low\"]"), "{said}");
}

/// The verdict of a program refuses each function that no crate has a body for, so one that passes has them all.
#[test]
fn a_program_that_has_the_bodies_is_proven() {
    let disk = crates("unsafe extern \"Rattle\" { fn f(); }");
    assert!(disk[0].is_foreign);
    let plan = planned(&disk, &PROVE);
    let said = verdict(&plan, &disk, &PROVE);
    assert!(said.starts_with("proven"), "{said}");
    assert!(
        plan.steps()
            .all(|it| !it.1.command.contains(&"--axiom".to_owned()))
    );
}

type Lie = (&'static str, fn(&mut [Crate]));

#[test]
fn a_plan_for_other_crates_is_refused() {
    let lies: [Lie; 7] = [
        ("omits a file of the library", |it| {
            it[0].files.remove("src/inner.rt").expect("a file");
        }),
        ("omits a file of the program", |it| {
            it[1].files.remove("src/own.rt").expect("a file");
        }),
        ("omits a proof", |it| {
            it[0].files.remove("proofs/Lib.antt").expect("a file");
        }),
        (
            "says that only the program has a file of the library",
            |it| {
                assert!(it[0].of_program.insert("src/inner.rt".to_owned()));
            },
        ),
        ("says so of a specification", |it| {
            assert!(it[0].of_program.insert("specs/Lib.antt".to_owned()));
        }),
        ("swaps a hash", |it| {
            it[0].files.insert("src/inner.rt".to_owned(), file("other"));
        }),
        ("swaps a hash of the program", |it| {
            it[1].files.insert("src/own.rt".to_owned(), file("other"));
        }),
    ];
    let disk = crates("fn f() {}");
    for (what, lie) in lies {
        let mut told = disk.clone();
        lie(&mut told);
        let plan = planned(&told, &PROVE);
        // It would be believed if the runner took the planner's word.
        let said = verdict(&plan, &told, &PROVE);
        assert!(said.starts_with("proven"), "{what}: {said}");
        assert_eq!(verdict(&plan, &disk, &PROVE), "wrong", "{what}");
    }
}

/// Of a library, which has no verdict that would refuse the contracts. That of a program does, so its plan is the same either way.
#[test]
fn a_foreign_declaration_can_not_be_hidden() {
    let library = |inner: &str| {
        let of = |folder: &str, files: [(&str, &str); 2]| {
            let files = files.map(|it| (it.0.to_owned(), it.1.into()));
            seen(folder, &Files::from(files))
        };
        let low = [("src/lib.rt", "pub mod inner;"), ("src/inner.rt", inner)];
        let top = [("src/lib.rt", "pub mod own;"), ("src/own.rt", "")];
        stacked(&[of("rattle/low", low), of("rattle/top", top)])
    };
    for inner in [
        "unsafe extern \"C\" { fn f(); }",
        "extern{}",
        "unsafe extern \"Rattle\" { fn f(); }",
        "extern\u{b}\"Rattle\" {}",
        "extern\u{e9}",
        "// extern",
    ] {
        let disk = library(inner);
        let said = verdict(&planned(&disk, &PROVE), &disk, &PROVE);
        assert!(said.starts_with("conditional [\"low\"]"), "{inner}: {said}");
        let mut told = disk.clone();
        told[0].is_foreign = false;
        let plan = planned(&told, &PROVE);
        let said = verdict(&plan, &told, &PROVE);
        assert!(said.starts_with("proven"), "{inner}: {said}");
        assert_eq!(verdict(&plan, &disk, &PROVE), "wrong", "{inner}");
    }
}

#[test]
fn a_trial_is_no_proof_whatever_the_plan_calls_it() {
    let disk = crates("fn f() {}");
    let honest = planned(&disk, &PROVE);
    let (aim, seed) = (honest.aims().last().expect("a claim"), passing(&honest));
    let mut trials = 0;
    for id in &aim.needs {
        let mut step = honest.step(*id).expect("a step").clone();
        if !matches!(step.kind, Kind::Theorem | Kind::Verdict) {
            continue;
        }
        step.command.push("--trial".to_owned());
        let plan = honest.replaced(*id, step);
        // The same steps pass.
        let trial = run(&plan, seed);
        let is_done = |it| matches!(trial.state(it), State::Passed(_));
        assert!(aim.needs.iter().all(|it| is_done(*it)));
        let said = trial.verdict(aim, &subject(&disk, aim), role(&PROVE, aim));
        assert_eq!(said, "wrong");
        trials += 1;
    }
    assert!(trials > 1, "{trials}");
}
