use super::*;
use crate::simulate::{library, logic, plan, printing, program, stacked, tools};
use alloc::collections::BTreeSet;

const PROVE: Mode = Mode::Prove { executable: false };

fn step<'a>(plan: &'a Plan, name: &str) -> &'a Step {
    plan.steps().find(|it| it.1.name() == name).unwrap().1
}

#[test]
fn each_file_that_a_command_names_is_there() {
    let ends = [
        (library("b"), PROVE),
        (program("b"), PROVE),
        (program("b"), Mode::Prove { executable: true }),
        (library("b"), Mode::Tests),
        (
            library("b"),
            Mode::Trial {
                only: words(["f", "g-h"]),
            },
        ),
        (program("b"), Mode::Trial { only: Vec::new() }),
        (program("b"), Mode::Unproved),
    ];
    for (last, mode) in ends {
        let mut plan = Plan::new();
        let printing = printing();
        let printing = (last.has("src/main.rt") && mode == PROVE).then_some(&printing);
        let crates = stacked(&[library("a"), last]);
        plan.add(&crates, &mode, &logic(), &tools(), printing)
            .unwrap();
        for (id, step) in plan.steps() {
            for (path, from) in &step.inputs {
                if let From::Step(before) = from {
                    assert!(*before < id, "{} runs before {path}", step.name());
                    assert!(
                        plan.step(*before).unwrap().outputs.contains(path),
                        "nothing writes {path}"
                    );
                }
            }
            let named = step
                .command
                .iter()
                .flat_map(|it| it.split(['=', ',', ' ', '>', '<']));
            for path in named.filter(|it| it.starts_with("/proofs/") || it.starts_with("/crates/"))
            {
                let is_there =
                    step.inputs.contains_key(path) || step.outputs.iter().any(|it| it == path);
                assert!(
                    is_there || step.kept.as_deref() == Some(&format!("{path}.cache")),
                    "{} names {path}",
                    step.name()
                );
            }
        }
    }
}

#[test]
fn a_proof_sees_only_what_it_should() {
    let plan = plan(&[library("a"), program("b")], &PROVE);
    let sees = |name: &str, part: &str| {
        step(&plan, name)
            .inputs
            .keys()
            .any(|it| it.starts_with(part))
    };
    // What only a proof reads must not rebuild what others wait for.
    for name in ["a.interface", "a.bodies", "a.contracts"] {
        assert!(!sees(name, "/crates/a/proofs"), "{name}");
    }
    assert!(!sees("a.interface", "/crates/a/specs") && sees("a.contracts", "/crates/a/specs"));
    assert!(sees("a.theorem", "/crates/a/proofs") && sees("b.theorem", "/crates/b/specs"));
    // A crate sees the contracts of those below, never their source.
    assert!(
        !plan.steps().any(|it| it.1.crate_name == "b"
            && it.1.inputs.keys().any(|it| it.starts_with("/crates/a/")))
    );
    let verdict = step(&plan, "b.mir");
    for input in ["a.typing", "b.theorem", "a.rtb", "b.rtb"] {
        assert!(
            verdict.inputs.contains_key(&format!("/proofs/{input}")),
            "{input}"
        );
    }
}

#[test]
fn only_a_trial_can_try() {
    for mode in [
        PROVE,
        Mode::Prove { executable: true },
        Mode::Tests,
        Mode::Unproved,
    ] {
        let last = if mode == Mode::Tests {
            library("b")
        } else {
            program("b")
        };
        for (_, step) in plan(&[library("a"), last], &mode).steps() {
            let words: BTreeSet<_> = step.command.iter().map(String::as_str).collect();
            assert!(
                !words.contains("--trial") && !words.contains("--only") && step.kept.is_none(),
                "{}",
                step.name()
            );
            assert_eq!(words.contains("--unproved"), mode == Mode::Unproved);
        }
    }
    let plan = plan(
        &[library("a"), library("b")],
        &Mode::Trial {
            only: words(["f", "g-h"]),
        },
    );
    let trial = step(&plan, "b.trial");
    assert!(
        trial
            .command
            .windows(5)
            .any(|it| it == ["--only", "f", "--only", "g-h", "--no-callees"])
    );
    let all = self::plan(&[library("a")], &Mode::Trial { only: Vec::new() });
    let whole = &step(&all, "a.trial").command;
    assert!(!whole.contains(&"--only".to_owned()) && !whole.contains(&"--no-callees".to_owned()));
    assert!(trial.outputs.is_empty() && !trial.kind.is_reusable() && !trial.kind.proves());
    // It doesn't wait for a proof of those below.
    assert!(plan.steps().all(|it| it.1.kind != Kind::Theorem));
}

#[test]
fn crates_that_programs_share_are_proved_once() {
    let mut plan = Plan::new();
    for name in ["b", "c", "b"] {
        let crates = stacked(&[library("a"), program(name)]);
        plan.add(&crates, &PROVE, &logic(), &tools(), None).unwrap();
    }
    let names: Vec<_> = plan.steps().map(|it| it.1.name()).collect();
    assert_eq!(names.iter().collect::<BTreeSet<_>>().len(), names.len());
    assert_eq!(plan.aims().len(), 3);
    assert_eq!(plan.aims()[plan.newest()].folder, "rattle/b");
    let exports: Vec<_> = plan.exports().iter().map(|it| it.name.as_str()).collect();
    assert_eq!(exports, ["b.mir", "c.mir"]);
}

#[test]
fn a_mode_that_does_not_fit_is_refused() {
    let refused = |crates: &[Crate], mode| {
        Plan::new()
            .add(&stacked(crates), &mode, &logic(), &tools(), None)
            .unwrap_err()
    };
    let b = "rattle/b".to_owned();
    let executable = Mode::Prove { executable: true };
    assert_eq!(
        refused(&[library("b")], executable),
        Error::NotAProgram(b.clone())
    );
    assert_eq!(
        refused(&[library("b")], Mode::Unproved),
        Error::NotAProgram(b.clone())
    );
    assert_eq!(
        refused(&[program("b")], Mode::Tests),
        Error::NotALibrary(b.clone())
    );
    assert_eq!(
        refused(&[program("b"), library("a")], PROVE),
        Error::ProgramBelow(b.clone())
    );
    let mut rootless = library("b");
    rootless.files.remove("src/lib.rt");
    assert_eq!(refused(&[rootless], PROVE), Error::NoRoot(b));
    assert!(matches!(
        refused(&[library("b"), library("b")], PROVE),
        Error::Manifest(manifest::Error::Twice { .. })
    ));
    assert!(matches!(refused(&[], PROVE), Error::Manifest(_)));
}

/// Which crates come before it in a program's list says nothing of what it uses.
#[test]
fn a_crate_sees_only_what_it_uses() {
    let using = |it: Crate, below: &[&str]| Crate {
        below: below.iter().map(ToString::to_string).collect(),
        ..it
    };
    let mut plan = Plan::new();
    let (a, b) = (library("a"), library("b"));
    let c = using(library("c"), &["a"]);
    for crates in [
        &[a.clone(), c.clone(), using(program("d"), &["a", "c"])][..],
        &[
            b.clone(),
            a.clone(),
            c.clone(),
            using(program("e"), &["b", "a", "c"]),
        ],
    ] {
        plan.add(crates, &PROVE, &logic(), &tools(), None).unwrap();
    }
    let of = |name| plan.steps().filter(|it| it.1.crate_name == name).count();
    assert_eq!((of("a"), of("c")), (5, 5), "each is proved once");
    let aim = plan
        .aims()
        .iter()
        .find(|it| it.folder == "rattle/c")
        .unwrap();
    let names = aim
        .needs
        .iter()
        .map(|it| &plan.step(*it).unwrap().crate_name);
    assert_eq!(names.collect::<BTreeSet<_>>().len(), 2);
    // What only a program's list has would be proved, and yet nobody would say so.
    for (crates, name) in [
        (&[a.clone(), using(program("d"), &[])][..], "a"),
        (
            &[
                using(library("c"), &["b"]),
                b,
                using(program("d"), &["c", "b"]),
            ],
            "b",
        ),
    ] {
        let refused = Plan::new().add(crates, &PROVE, &logic(), &tools(), None);
        assert!(matches!(refused, Err(Error::NotBelow(_, dep)) if dep == name));
    }
}
