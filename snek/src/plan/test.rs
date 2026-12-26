use super::*;
use crate::simulate::{file, foreign, library, logic, plan, printing, program, stacked, tools};
use alloc::collections::BTreeSet;

const PROVE: Mode = Mode::Prove { executable: None };

fn step<'a>(plan: &'a Plan, name: &str) -> &'a Step {
    plan.steps().find(|it| it.1.name() == name).unwrap().1
}

fn joined(axiom: Option<&str>) -> Mode {
    Mode::Joined {
        image: file("image"),
        axioms: axiom.map(|it| vec![it.to_owned()]),
    }
}

/// Runs the step that compares a verdict's axioms with the committed ones, on these files.
fn compares(committed: Option<&str>, listed: &str) -> Result<(), String> {
    let plan = plan(&[library("a"), program("b")], &Mode::Linked(foreign()));
    let step = step(&plan, "b.axioms");
    let folder = tempfile::tempdir().unwrap();
    let (ours, theirs) = (folder.path().join("ours"), folder.path().join("theirs"));
    if let Some(it) = committed {
        std::fs::write(&ours, it).unwrap();
    }
    std::fs::write(&theirs, listed).unwrap();
    let (program, words) = step.command.split_first().unwrap();
    let (script, _paths) = words.split_at(words.len() - 2);
    let mut command = std::process::Command::new(program);
    let output = command.args(script).args([ours, theirs]).output().unwrap();
    if output.status.success() {
        return Ok(());
    }
    Err(String::from_utf8(output.stderr).unwrap())
}

#[test]
fn only_the_committed_axioms_pass() {
    let listed = "head\n\naxiom a::f\n    pub fn f();\n";
    let committed = "head\n\naxiom a::f\n    // Why: it does.\n    pub fn f();\n";
    // One that has nothing but a reason has no axiom.
    let reason = "    // Why: it does.\n";
    for (ours, theirs) in [
        (committed, listed),
        (listed, listed),
        ("", ""),
        (reason, ""),
    ] {
        assert_eq!(compares(Some(ours), theirs), Ok(()));
    }
    for (ours, theirs) in [
        (Some(committed), "head\n"),
        (Some("head\n"), listed),
        (None, listed),
        (None, ""),
    ] {
        let said = compares(ours, theirs).unwrap_err();
        assert!(said.contains("rests on other axioms"), "{said}");
    }
    // It says what is new, so that someone can commit that.
    assert!(compares(None, listed).unwrap_err().contains("> axiom a::f"));
}

#[test]
fn a_verdict_takes_only_the_axioms_that_it_was_given() {
    let axioms = |mode: &Mode| {
        let plan = plan(&[library("a"), program("b")], mode);
        let steps: Vec<_> = plan.steps().map(|it| it.1.clone()).collect();
        let words = steps.iter().flat_map(|it| it.command.windows(2));
        let named: Vec<_> = words
            .filter(|it| it[0] == "--axiom")
            .map(|it| it[1].clone())
            .collect();
        // Whatever takes the image shows it in its key.
        for step in steps {
            let is_named = step.command.iter().any(|it| it == "/image");
            assert_eq!(is_named, step.inputs.contains_key("/image"));
            assert_eq!(
                is_named,
                step.command.iter().any(|it| it == "--foreign-stack")
            );
        }
        named
    };
    assert_eq!(axioms(&joined(Some("b::f"))), ["b::f"]);
    // Neither crate declares a foreign function here, so there is nothing to take.
    for mode in [
        PROVE,
        joined(None),
        Mode::Foreign,
        Mode::Unproved,
        Mode::Linked(foreign()),
    ] {
        assert!(axioms(&mode).is_empty());
    }
    let mut below = library("a");
    below.is_foreign = true;
    let plan = plan(
        &[below, library("z"), program("b")],
        &Mode::Linked(foreign()),
    );
    let verdict = &step(&plan, "b.executable").command;
    let taken: Vec<_> = verdict.windows(2).filter(|it| it[0] == "--axiom").collect();
    assert_eq!(taken, [["--axiom", "a"]]);
    // Someone committed each that it took, and what they are is from that verdict.
    let compared = step(&plan, "b.axioms");
    assert_eq!(
        compared.inputs["/crates/b/list.axioms"],
        From::File(foreign().axioms.1.unwrap())
    );
    let Some(Claim::Conditional {
        axioms: Some((id, list)),
        ..
    }) = plan.aims().last().map(|it| &it.claim)
    else {
        panic!()
    };
    assert_eq!(compared.inputs[list], From::Step(*id));
}

#[test]
fn each_file_that_a_command_names_is_there() {
    let ends = [
        (library("b"), PROVE),
        (program("b"), PROVE),
        (
            program("b"),
            Mode::Prove {
                executable: Some(Level::Default),
            },
        ),
        (library("b"), Mode::Tests),
        (
            library("b"),
            Mode::Trial {
                only: words(["f", "g-h"]),
            },
        ),
        (program("b"), Mode::Trial { only: Vec::new() }),
        (program("b"), Mode::Unproved),
        (
            program("b"),
            Mode::Entry {
                path: "b::f".to_owned(),
            },
        ),
        (
            program("b"),
            Mode::Marks {
                functions: file("functions"),
            },
        ),
        (program("b"), Mode::Foreign),
        (library("b"), Mode::Foreign),
        (library("b"), joined(None)),
        (program("b"), joined(Some("b::f"))),
        (program("b"), Mode::Linked(foreign())),
    ];
    for (last, mode) in ends {
        let mut plan = Plan::new();
        let printing = printing();
        let printing = (last.has("src/main.rt") && mode == PROVE).then_some(&printing);
        let mut below = library("a");
        below.is_foreign = true;
        let crates = stacked(&[below, last]);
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
fn printing_sees_the_types_of_the_crates_below() {
    let mut plan = Plan::new();
    let printing = printing();
    let crates = stacked(&[library("a"), program("b")]);
    plan.add(&crates, &PROVE, &logic(), &tools(), Some(&printing))
        .unwrap();
    let (_, step) = plan.steps().find(|it| it.1.kind == Kind::Print).unwrap();
    for name in ["a", "b"] {
        assert!(
            step.inputs.contains_key(&format!("/proofs/{name}.rti")),
            "{name}"
        );
    }
}

#[test]
fn the_interpreter_sees_only_what_a_function_reaches() {
    let mut plan = Plan::new();
    let mut printing = printing();
    let more = "b::m::g_cases".to_owned();
    printing.wanted.interpreted.push(more.clone());
    printing.cases.insert(more, file("more"));
    let crates = stacked(&[library("a"), program("b")]);
    plan.add(&crates, &PROVE, &logic(), &tools(), Some(&printing))
        .unwrap();
    let print = plan.steps().find(|it| it.1.kind == Kind::Print).unwrap().0;
    let steps: Vec<_> = plan
        .steps()
        .filter(|it| it.1.kind == Kind::Answers)
        .collect();
    let names: Vec<_> = steps.iter().map(|it| it.1.name()).collect();
    assert_eq!(names, ["b.f_cases.answers", "b.g_cases.answers"]);
    let Claim::Answered { ran, .. } = &plan.aims().last().unwrap().claim else {
        panic!()
    };
    assert!(steps.iter().map(|it| it.0).eq(ran.iter().map(|it| it.0)));
    let each = [("f_cases", "cases"), ("g_cases", "more")];
    for ((id, step), (name, cases)) in steps.into_iter().zip(each) {
        let slice = format!("/proofs/b.{name}.slice");
        let sees: Vec<_> = step.inputs.keys().map(String::as_str).collect();
        let expected = [
            "/ours/interpret.sh",
            &slice,
            "/proofs/cases.txt",
            "/proofs/interpret",
        ];
        assert_eq!(sees, expected);
        assert_eq!(step.inputs[&slice], From::Step(print));
        assert_eq!(step.inputs["/proofs/cases.txt"], From::File(file(cases)));
        assert!(plan.aims().last().unwrap().needs.contains(&id));
    }
}

#[test]
fn only_a_program_sees_its_own_files() {
    let mut both = library("a");
    let more = ["src/main.rt", "src/cases.rt"].map(ToOwned::to_owned);
    both.files.extend(more.clone().map(|it| (it, file("a"))));
    both.of_program = more.clone().into();
    let seen = |crates: &[Crate], mode: &Mode| {
        let plan = plan(crates, mode);
        let inputs = plan.steps().flat_map(|it| it.1.inputs.keys().cloned());
        let own = more.each_ref().map(|it| format!("/crates/a/{it}"));
        inputs.filter(|it| own.contains(it)).count()
    };
    assert_eq!(seen(&[both.clone(), program("b")], &PROVE), 0);
    assert_eq!(seen(&[both.clone()], &Mode::Tests), 0);
    // The interface, the bodies and the theorem.
    assert_eq!(seen(&[both], &PROVE), 6);
}

#[test]
fn a_file_keeps_the_folders_in_its_name() {
    let mut one = library("a");
    let paths = [
        "specs/specs/It.antt",
        "lemmas/lemmas/It.antt",
        "proofs/proofs/It.antt",
    ];
    let paths = paths.map(|it| (it.to_owned(), file(it)));
    one.files.extend(paths);
    let plan = plan(&[one], &PROVE);
    let has = |name: &str, word: &str| step(&plan, name).command.iter().any(|it| it == word);
    assert!(has(
        "a.contracts",
        "specs/It.antt=/crates/a/specs/specs/It.antt"
    ));
    assert!(has(
        "a.contracts",
        "Lemmas/lemmas/It.antt=/crates/a/lemmas/lemmas/It.antt"
    ));
    assert!(has(
        "a.theorem",
        "proofs/It.antt=/crates/a/proofs/proofs/It.antt"
    ));
}

#[test]
fn only_a_trial_can_try() {
    for mode in [
        PROVE,
        Mode::Prove {
            executable: Some(Level::Default),
        },
        Mode::Prove {
            executable: Some(Level::O3),
        },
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
    assert!(trial.outputs.is_empty() && !trial.kind.is_reusable() && trial.kind.proof().is_none());
    // It doesn't wait for a proof of those below.
    assert!(plan.steps().all(|it| it.1.kind != Kind::Theorem));
}

#[test]
fn only_o3_optimizes_and_never_the_mir() {
    for (level, wanted) in [(Level::Default, false), (Level::O3, true)] {
        let mode = Mode::Prove {
            executable: Some(level),
        };
        let plan = plan(&[library("a"), program("b")], &mode);
        for (_, it) in plan.steps() {
            let is_program = it.outputs == ["/proofs/b"];
            let is_fast =
                ["-O3", "--whole-program"].map(|word| it.command.iter().any(|it| it == word));
            assert_eq!(is_fast, [wanted && is_program; 2], "{}", it.name());
        }
        // Without the executable, the program isn't proven.
        let needs = &plan.aims()[plan.newest()].needs;
        assert!(
            needs
                .iter()
                .any(|it| plan.step(*it).unwrap().outputs == ["/proofs/b"])
        );
    }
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
    let executable = Mode::Prove {
        executable: Some(Level::Default),
    };
    assert_eq!(
        refused(&[library("b")], executable),
        Error::NotAProgram(b.clone())
    );
    assert_eq!(
        refused(&[library("b")], joined(Some("b"))),
        Error::NotAProgram(b.clone())
    );
    assert_eq!(
        refused(&[library("b")], Mode::Linked(foreign())),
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

#[test]
fn only_a_count_outlives_its_run() {
    let programs = Programs {
        crate_name: "b".to_owned(),
        programs: ["now", "base"].map(crate::simulate::file).into(),
        cases: ["f", "g"].map(crate::simulate::file).into(),
        lacks: vec![1],
    };
    let mut plan = Plan::new();
    let (count, time) = (plan.count(&programs, "/nix/store/v"), plan.time(&programs));
    // What the base lacks isn't timed there.
    assert!(
        plan.step(time)
            .unwrap()
            .command
            .ends_with(&words(["2", "2", "1"]))
    );
    // Another Valgrind may count another number.
    assert_ne!(count, plan.count(&programs, "/nix/store/w"));
    for (id, is_reusable) in [(count, true), (time, false)] {
        let step = plan.step(id).unwrap();
        assert_eq!(step.kind.is_reusable(), is_reusable);
        assert!(step.kind.proof().is_none() && step.outputs == [MEASURED]);
        let inputs: Vec<_> = step.inputs.keys().map(String::as_str).collect();
        assert_eq!(
            inputs,
            ["/cases/0.txt", "/cases/1.txt", "/programs/0", "/programs/1"]
        );
    }
}

/// A library that is below many is planned once. The plan is the same as if it were planned for each, also when a crate of the same
/// name has other files, uses others or is only tried.
#[test]
fn what_was_planned_before_is_planned_the_same() {
    let mut other = library("b");
    other.files.insert("src/lib.rt".to_owned(), file("other"));
    let mut foreign = library("a");
    foreign.is_foreign = true;
    let trial = Mode::Trial { only: Vec::new() };
    let chains = [
        (vec![library("a"), library("b")], &PROVE),
        (vec![library("b")], &trial),
        (vec![library("a"), library("b"), program("c")], &PROVE),
        (vec![library("b"), library("d")], &PROVE),
        (vec![library("a"), other, library("d")], &PROVE),
        (vec![library("a"), library("b")], &Mode::Tests),
        (vec![foreign, library("b"), program("c")], &PROVE),
        (vec![library("a"), library("b"), library("d")], &trial),
        (vec![library("a"), library("b")], &PROVE),
    ];
    let (mut kept, mut afresh) = (Plan::new(), Plan::new());
    for (crates, mode) in chains {
        for plan in [&mut kept, &mut afresh] {
            let crates = stacked(&crates);
            plan.add(&crates, mode, &logic(), &tools(), None).unwrap();
        }
        afresh.libraries.clear();
        assert_eq!(kept.steps, afresh.steps);
        assert_eq!(kept.exports, afresh.exports);
        assert_eq!(kept.newest, afresh.newest);
        let aims = |plan: &Plan| -> Vec<_> {
            let aims = plan.aims.iter();
            aims.map(|it| (it.folder.clone(), it.claim.clone(), it.needs.clone()))
                .collect()
        };
        assert_eq!(aims(&kept), aims(&afresh));
    }
    // With another logic they are other steps.
    let mut less = logic();
    less.crates.pop();
    let before = kept.steps.len();
    kept.add(&[library("a")], &PROVE, &less, &tools(), None)
        .unwrap();
    assert!(kept.steps.len() > before);
}

/// So the names for a missed `--only` cost nothing where a proof was, and wait for none where there was none.
#[test]
fn bodies_alone_are_those_of_a_proof() {
    let crates = [library("a"), program("b")];
    let (alone, proof) = (plan(&crates, &Mode::Bodies), plan(&crates, &PROVE));
    let names: Vec<_> = alone.steps().map(|it| it.1.name()).collect();
    assert_eq!(names, ["a.interface", "b.interface", "b.bodies"]);
    for name in ["a.interface", "b.interface", "b.bodies"] {
        let (alone, proof) = (step(&alone, name), step(&proof, name));
        assert_eq!(
            (&alone.command, &alone.inputs),
            (&proof.command, &proof.inputs)
        );
    }
    assert_eq!(alone.aims()[0].claim, Claim::Unproved);
}

#[test]
fn only_the_program_proves_with_its_program_deps() {
    let root = toml::from_str(include_str!("../../../snek.toml")).unwrap();
    let entries = [
        ("record", ""),
        ("dual", "program-deps = ['record']"),
        ("consumer", "deps = ['dual']"),
    ];
    let entries = entries.map(|(name, text)| (name.to_owned(), toml::from_str(text).unwrap()));
    let manifest = manifest::Manifest::new(root, entries.into()).unwrap();
    let mut dual = library("dual");
    dual.files.insert("src/main.rt".into(), file("main"));
    dual.of_program.insert("src/main.rt".into());
    for (root, mode, has_record) in [
        ("dual", PROVE, true),
        ("dual", Mode::Tests, false),
        ("consumer", PROVE, false),
    ] {
        let folders = match mode {
            Mode::Tests => manifest.library_chain(root),
            _ => manifest.chain(root),
        }
        .unwrap();
        let crates: Vec<_> = folders
            .iter()
            .map(|name| match name.as_str() {
                "dual" => dual.clone(),
                "consumer" => program(name),
                _ => library(name),
            })
            .collect();
        let plan = plan(&crates, &mode);
        for kind in [Kind::Contracts, Kind::Theorem, Kind::Verdict] {
            let steps = plan
                .steps()
                .map(|(_, step)| step)
                .filter(|it| it.kind == kind);
            let mut paths = steps
                .flat_map(|it| it.inputs.keys().chain(&it.outputs))
                .peekable();
            assert!(paths.peek().is_some(), "{root} {mode:?} {kind:?}");
            assert_eq!(
                paths.any(|path| path.starts_with("/proofs/record.")),
                has_record,
                "{root} {mode:?} {kind:?}"
            );
        }
    }
}
