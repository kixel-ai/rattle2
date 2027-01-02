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

#[test]
fn defaults_select_the_system_allocator_and_a_single_unit() {
    let plan = Plan::default();
    assert_eq!(plan.hosted_codegen.allocator, "system");
    assert_eq!(plan.hosted_codegen.cgus.get(), 1);
    assert_eq!(plan.hosted_codegen.features, "");
}

#[test]
fn only_standalone_programs_take_the_hosted_choices() {
    let command = |features: &str, standalone| {
        let codegen = HostedCodegen {
            features: features.into(),
            ..HostedCodegen::default()
        };
        let plan = Plan::new().for_hosted(true).hosted_codegen(codegen);
        plan.hosted_build_command("a::main", None, true, standalone)
    };
    let plain = command("", true);
    assert!(!plain.contains(&"--features".to_owned()));
    let fast = command("+sha", true);
    assert_eq!(
        fast.strip_prefix(&plain[..]),
        Some(&words(["--features", "+sha"])[..])
    );
    assert_ne!(command("+sha,+avx2", true), fast);
    assert_eq!(command("+sha", false), command("", false));
}

#[test]
fn hosted_runner_uses_the_unified_builder() {
    let mut runner = program("snek_runner");
    runner.is_foreign = true;
    let crates = stacked(&[library("ledger"), runner]);
    let mut plan = Plan::new().for_hosted(true);
    plan.add(
        &crates,
        &Mode::HostedLinked {
            committed: foreign().axioms,
            executable: Some(Level::Default),
        },
        &logic(),
        &tools(),
        None,
    )
    .unwrap();
    let hosted = plan
        .steps()
        .find(|(_, step)| step.command.first().map(String::as_str) == Some(HOSTED_BUILD))
        .expect("hosted runner build");
    assert!(
        hosted
            .1
            .command
            .iter()
            .any(|it| it == "snek_runner::hosted")
    );
    assert!(
        hosted
            .1
            .inputs
            .contains_key("proofs/snek_runner.hosted.json")
    );
    let package = plan
        .steps()
        .find(|(_, step)| step.outputs == ["proofs/snek_runner.hosted.json"])
        .expect("hosted runner package");
    assert!(package.1.inputs.contains_key("proofs/ledger.expansion"));
    assert!(
        package
            .1
            .command
            .iter()
            .any(|it| it == "proofs/ledger.expansion")
    );
    assert!(
        package
            .1
            .command
            .starts_with(&words(["hosted-mirtext", "package"]))
    );
    assert!(
        package
            .1
            .command
            .windows(2)
            .any(|it| { it[0] == "proofs/snek_runner.whole" && it[1] == "snek_runner" })
    );
    assert!(!hosted.1.command.iter().any(|it| it == "--unproved"));
    for suffix in [HOSTED_JOINED, HOSTED_PROVEN] {
        assert!(hosted.1.inputs.keys().any(|it| it.ends_with(suffix)));
    }
    let verdict = plan
        .steps()
        .find(|(_, it)| it.kind == Kind::Verdict)
        .unwrap()
        .1;
    assert!(
        verdict
            .command
            .windows(3)
            .any(|it| it == ["--mir", "--axiom", "snek_runner"])
    );
    assert!(!verdict.command.iter().any(|it| it == "--image"));
    assert_eq!(
        verdict.outputs,
        ["proofs/snek_runner.mir", "proofs/snek_runner.mir.axioms"]
    );
    let compared = step(&plan, "snek_runner.axioms");
    assert_eq!(
        compared.inputs["crates/snek_runner/list.axioms"],
        From::File(foreign().axioms.1.unwrap())
    );
    let proof = plan
        .aims()
        .iter()
        .find(|aim| aim.folder == "rattle/snek_runner")
        .unwrap();
    assert!(matches!(
        proof.claim,
        Claim::Conditional {
            axioms: Some(_),
            ..
        }
    ));
    let kinds: Vec<_> = proof
        .needs
        .iter()
        .map(|id| plan.step(*id).unwrap().kind)
        .collect();
    assert!(kinds.contains(&Kind::Theorem) && kinds.contains(&Kind::Verdict));
    assert!(!kinds.contains(&Kind::Build));
    assert!(
        !plan
            .steps()
            .any(|(_, step)| matches!(step.kind, Kind::Image))
    );
}

#[test]
fn hosted_runner_plain_proof_does_not_build_an_executable() {
    let mut runner = program("snek_runner");
    runner.is_foreign = true;
    let crates = stacked(&[runner]);
    let mut plan = Plan::new().for_hosted(true);
    plan.add(
        &crates,
        &Mode::HostedLinked {
            executable: None,
            committed: foreign().axioms,
        },
        &logic(),
        &tools(),
        None,
    )
    .unwrap();
    assert!(
        !plan
            .steps()
            .any(|(_, step)| { step.command.first().map(String::as_str) == Some(HOSTED_BUILD) })
    );
    assert!(
        plan.aims()
            .iter()
            .any(|aim| { matches!(aim.claim, Claim::Conditional { .. }) })
    );
    assert!(
        !plan
            .aims()
            .iter()
            .any(|aim| matches!(aim.claim, Claim::Proven { .. }))
    );
}

/// A conditional MIR verdict needs no executable.
#[test]
fn a_hosted_plan_proves_a_foreign_program_and_builds_none() {
    let add = |executable| {
        let mut it = program("native_ffi");
        it.is_foreign = true;
        let mut plan = Plan::new().for_hosted(true);
        let mode = Mode::HostedLinked {
            executable,
            committed: foreign().axioms,
        };
        let added = plan.add(&stacked(&[it]), &mode, &logic(), &tools(), None);
        added.map(|()| plan)
    };
    let plan = add(None).unwrap();
    let kinds: Vec<_> = plan.steps().map(|(_, step)| step.kind).collect();
    assert!(kinds.contains(&Kind::Theorem) && kinds.contains(&Kind::Verdict));
    let is_native = |it: &Kind| matches!(it, Kind::Image | Kind::Build);
    assert!(!kinds.iter().any(is_native), "{kinds:?}");
    let claims: Vec<_> = plan.aims().iter().map(|it| &it.claim).collect();
    let [
        Claim::Conditional {
            axioms: Some(_), ..
        },
    ] = claims[..]
    else {
        panic!("{claims:?}");
    };
    let refused = add(Some(Level::Default)).unwrap_err().to_string();
    assert!(refused.contains("hosted mir2llvm refuses"), "{refused}");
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
            let is_named = step.command.iter().any(|it| it == "image");
            assert_eq!(is_named, step.inputs.contains_key("image"));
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
        compared.inputs["crates/b/list.axioms"],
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
            for path in named.filter(|it| it.starts_with("proofs/") || it.starts_with("crates/")) {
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
        assert!(!sees(name, "crates/a/proofs"), "{name}");
    }
    assert!(!sees("a.interface", "crates/a/specs") && sees("a.contracts", "crates/a/specs"));
    assert!(sees("a.theorem", "crates/a/proofs") && sees("b.theorem", "crates/b/specs"));
    // `--untracked` keeps a leaf edit from invalidating a dependent theorem.
    // Compilation still needs only interfaces.
    assert!(!sees("b.theorem", "crates/a/src") && !sees("b.bodies", "crates/a/src"));
    let verdict = step(&plan, "b.mir");
    for input in ["a.typing", "b.theorem", "a.rtb", "b.rtb"] {
        assert!(
            verdict.inputs.contains_key(&format!("proofs/{input}")),
            "{input}"
        );
    }
}

#[test]
fn production_proofs_exclude_for_tests_files() {
    let mut it = library("a");
    for path in [
        "proofs/ForTests.antt",
        "proofs/ForTests/Sub.antt",
        "src/ForTests/Helper.rt",
        "specs/ForTests.antt",
        "lemmas/ForTests/L.antt",
        "proofs/ForTestsExtra.antt",
    ] {
        it.files.insert(path.to_owned(), file(path));
    }

    let production = plan(&[it.clone()], &PROVE);
    for name in ["a.contracts", "a.theorem"] {
        let step = step(&production, name);
        assert!(!step.command.iter().any(|it| is_for_tests(it)));
        assert!(
            !step
                .inputs
                .keys()
                .any(|it| is_for_tests(it) && !it.contains("/src/"))
        );
        assert!(
            step.inputs
                .keys()
                .any(|it| it.ends_with("src/ForTests/Helper.rt"))
        );
    }
    let tested = plan(&[it], &Mode::Tests);
    let contracts = step(&tested, "a-tests.contracts");
    let theorem = step(&tested, "a-tests.theorem");
    for planned in [contracts, theorem] {
        assert!(planned.command.iter().any(|it| is_for_tests(it)));
        assert!(
            planned
                .inputs
                .keys()
                .any(|it| is_for_tests(it) && !it.contains("/src/"))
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
            step.inputs.contains_key(&format!("proofs/{name}.rti")),
            "{name}"
        );
    }
}

#[test]
fn x64_can_mix_hosted_and_native_programs_and_harnesses() {
    use crate::ledger::{Target, target_of};

    let mut plan = Plan::new();
    let mut tools = tools();
    tools.native_x64 = true;
    let compile = Mode::Prove {
        executable: Some(Level::Default),
    };
    for (name, hosted, target) in [
        ("one", false, Target::Linux),
        ("two", true, Target::Hosted),
        ("three", false, Target::Linux),
    ] {
        plan = plan.for_hosted(hosted);
        plan.add(&[program(name)], &compile, &logic(), &tools, None)
            .unwrap();
        let executable = format!("proofs/{name}");
        let build = plan
            .steps()
            .find(|(_, step)| step.outputs == [executable.as_str()])
            .unwrap()
            .1;
        assert_eq!(build.command[0], if hosted { HOSTED_BUILD } else { RATTLE });
        assert_eq!(build.kind, if hosted { Kind::Build } else { Kind::Verdict });
        plan.add(&[library(name)], &Mode::Tests, &logic(), &tools, None)
            .unwrap();
        assert_eq!(target_of(&plan.aims()[plan.newest()].claim), Some(target));
        assert_eq!(plan.needs_hosted_driver(), name != "one");
    }
    for name in ["join", "mirtext"] {
        assert_eq!(
            step(&plan, &format!("{name}.build")).command,
            words(["tool", name])
        );
    }
}

#[test]
fn no_name_of_an_image_script_picks_the_driver() {
    let mut foreign = foreign();
    for script in ["hosted-print", HOSTED_BUILD] {
        foreign.image = script.to_owned();
        let mut one = program("one");
        one.is_foreign = true;
        let mut plan = Plan::new();
        plan.add(
            &[one],
            &Mode::Linked(foreign.clone()),
            &logic(),
            &tools(),
            None,
        )
        .unwrap();
        assert!(plan.steps().any(|(_, step)| step.command[0] == script));
        assert!(!plan.needs_hosted_driver());
    }
}

#[test]
fn hosted_printing_keeps_the_mir_verdict_and_interpreter_without_a_native_link() {
    let mut plan = Plan::new().for_hosted(true);
    let mut tools = tools();
    tools.native_x64 = true;
    plan.add(&[program("b")], &PROVE, &logic(), &tools, Some(&printing()))
        .unwrap();
    // The native runner takes this one.
    assert!(!plan.needs_hosted_driver());
    assert_eq!(step(&plan, "b.mir").kind, Kind::Verdict);
    assert!(plan.steps().any(|(_, step)| step.kind == Kind::Answers));
    assert!(!plan.steps().any(|(_, step)| step.outputs == ["proofs/b"]));
    let print = plan
        .steps()
        .find(|(_, step)| step.kind == Kind::Print)
        .unwrap()
        .1;
    assert_eq!(print.command[0], "hosted-print");
    assert!(!print.inputs.contains_key("proofs/b"));
}

#[test]
fn hosted_executable_depends_on_the_mir_package() {
    let mut plan = Plan::new();
    plan.hosted = true;
    let crates = stacked(&[program("b")]);
    plan.add(
        &crates,
        &Mode::Prove {
            executable: Some(Level::Default),
        },
        &logic(),
        &tools(),
        None,
    )
    .unwrap();
    let build = plan
        .steps()
        .find(|(_, it)| it.command.first().map(String::as_str) == Some(HOSTED_BUILD))
        .map(|(_, it)| it)
        .unwrap();
    let made = |output: &str| plan.steps().find(|(_, it)| it.outputs == [output]).unwrap();
    // What it compiles has what only a process calls. The proven MIR hasn't, so it compares `main` of both.
    let printed = [
        (".hosted.json", "proofs/b.whole", Some(DESTROY)),
        (HOSTED_JOINED, "proofs/b.whole", None),
        (HOSTED_PROVEN, "proofs/b.mir", None),
    ];
    assert_eq!(build.inputs.len(), printed.len());
    for (extension, from, more) in printed {
        let path = format!("proofs/b{extension}");
        let (id, step) = made(&path);
        assert_eq!(build.inputs[&path], From::Step(id));
        let roots: Vec<_> = ["b::main"].into_iter().chain(more).collect();
        assert_eq!(
            step.command[..3],
            words(["hosted-mirtext", "program", from])
        );
        assert_eq!(step.command[3..], roots);
        assert_eq!(step.inputs[from], From::Step(made(from).0));
    }
    assert_eq!(made("proofs/b.mir").1.kind, Kind::Verdict);
    assert!(made("proofs/b.whole").1.inputs.contains_key("proofs/b.rtb"));
    assert_eq!(build.outputs, ["proofs/b"]);
}

/// A record finds a step of the last run by its name, so two of one name would be taken for each other.
#[test]
fn no_two_steps_of_a_plan_have_one_name() {
    let modes = [
        Mode::Prove { executable: None },
        Mode::Prove {
            executable: Some(Level::Default),
        },
        Mode::Tests,
        Mode::Unproved,
    ];
    for hosted in [false, true] {
        for mode in &modes {
            let mut plan = Plan::new();
            plan.hosted = hosted;
            let last = match mode {
                Mode::Tests => library("b"),
                _ => program("b"),
            };
            let crates = stacked(&[library("a"), last]);
            plan.add(&crates, mode, &logic(), &tools(), None).unwrap();
            let mut names = BTreeSet::new();
            for (_, step) in plan.steps() {
                assert!(
                    names.insert(step.name()),
                    "{hosted} {mode:?} {}",
                    step.name()
                );
            }
        }
    }
}

#[test]
fn hosted_unproved_uses_the_unproved_output_name() {
    let mut plan = Plan::new();
    plan.hosted = true;
    let crates = stacked(&[program("b")]);
    plan.add(&crates, &Mode::Unproved, &logic(), &tools(), None)
        .unwrap();
    let build = plan
        .steps()
        .find(|(_, it)| it.command.first().map(String::as_str) == Some(HOSTED_BUILD))
        .map(|(_, it)| it)
        .unwrap();
    assert_eq!(build.outputs, ["proofs/b-unproved"]);
    assert_eq!(plan.exports()[0].name, "b-unproved");
}

#[test]
fn hosted_helpers_are_copied_with_their_attested_bytes() {
    let mut plan = Plan::new();
    plan.hosted = true;
    let mut tools = tools();
    let binary = file("mirtext binary");
    tools.hosted_helpers.insert("mirtext".to_owned(), binary);
    tools
        .stale_helpers
        .insert("interpret".to_owned(), file("stale source"));
    let crates = stacked(&[program("b")]);
    plan.add(&crates, &PROVE, &logic(), &tools, Some(&printing()))
        .unwrap();
    let helper = plan
        .steps()
        .find(|(_, it)| it.outputs == ["proofs/mirtext"])
        .map(|(_, it)| it)
        .unwrap();
    assert_eq!(helper.command, words(["copy-helper", "proofs/.mirtext"]));
    assert_eq!(helper.inputs["proofs/.mirtext"], From::File(binary));
    let rebuilt = plan
        .steps()
        .find(|(_, it)| it.outputs == ["proofs/interpret"])
        .map(|(_, it)| it)
        .unwrap();
    assert!(rebuilt.command.starts_with(&words(["missing-helper"])));
    assert!(
        rebuilt
            .command
            .iter()
            .any(|it| it.contains("source hash mismatch"))
    );
    assert!(rebuilt.inputs.is_empty());
}

#[test]
fn an_attested_hosted_helper_package_uses_the_unified_builder() {
    let mut plan = Plan::new();
    plan.hosted = true;
    let mut tools = tools();
    let package = file("mirtext hosted package");
    tools.hosted_packages.insert("mirtext".to_owned(), package);
    let crates = stacked(&[program("b")]);
    plan.add(&crates, &PROVE, &logic(), &tools, Some(&printing()))
        .unwrap();
    let helper = plan
        .steps()
        .find(|(_, it)| it.outputs == ["proofs/mirtext"])
        .map(|(_, it)| it)
        .unwrap();
    assert_eq!(
        helper.command,
        words([
            HOSTED_BUILD,
            "mirtext::main",
            env!("SNEK_HOSTED_DIGEST"),
            "--unproved",
            "--lto",
            "none",
            "--allocator",
            "system",
            "--cgus",
            "1",
        ])
    );
    assert_eq!(
        helper.inputs["proofs/mirtext.hosted.json"],
        From::File(package)
    );
}

#[test]
fn stale_hosted_helpers_are_packaged_before_the_unified_builder() {
    let mut plan = Plan::new();
    plan.hosted = true;
    let mut tools = tools();
    tools
        .stale_helpers
        .insert("interpret".to_owned(), file("stale source"));
    tools
        .hosted_tooling
        .insert("hosted_mir".to_owned(), file("hosted MIR compiler"));
    tools
        .hosted_tooling
        .insert("join".to_owned(), file("join compiler"));
    let crates = stacked(&[program("b")]);
    plan.add(&crates, &PROVE, &logic(), &tools, Some(&printing()))
        .unwrap();
    let package = plan
        .steps()
        .find(|(_, it)| it.outputs == ["proofs/interpret.hosted.json"])
        .expect("stale helper package");
    assert!(
        package
            .1
            .command
            .starts_with(&words(["hosted-helper", "interpret"]))
    );
    assert!(package.1.inputs.contains_key("ours/interpret/src/main.rt"));
    assert!(package.1.inputs.contains_key("proofs/hosted_mir"));
    assert!(package.1.inputs.contains_key("proofs/join"));
    let build = plan
        .steps()
        .find(|(_, it)| it.outputs == ["proofs/interpret"])
        .expect("stale helper hosted build");
    assert_eq!(
        build.1.inputs.get("proofs/interpret.hosted.json"),
        Some(&From::Step(package.0))
    );
}

#[test]
fn print_skips_the_discarded_smoke_run_off_x86_linux() {
    let script = include_str!("../../../rattle/print.sh");
    assert!(script.contains("[ \"$(uname -s)\" = Linux ] && [ \"$(uname -m)\" = x86_64 ]"));
    assert!(script.contains("\n\t\"./$crate\" >/dev/null\nfi"));
}

#[test]
fn the_interpreter_sees_only_what_a_function_reaches() {
    let mut plan = Plan::new();
    let mut printing = printing();
    let more = "b::m::g_cases".to_owned();
    printing.wanted.interpreted.push(more.clone());
    let cases = printing.cases.as_mut().unwrap();
    cases.insert(more, file("more"));
    let crates = stacked(&[library("a"), program("b")]);
    plan.add(&crates, &PROVE, &logic(), &tools(), Some(&printing))
        .unwrap();
    let print = plan.steps().find(|it| it.1.kind == Kind::Print).unwrap().0;
    assert!(
        plan.step(print)
            .unwrap()
            .inputs
            .contains_key("proofs/a.expansion")
    );
    assert!(
        step(&plan, "a.expand")
            .command
            .ends_with(&words(["crates/a/src/lib.rt"]))
    );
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
        let slice = format!("proofs/b.{name}.slice");
        let sees: Vec<_> = step.inputs.keys().map(String::as_str).collect();
        let expected = [&slice, "proofs/cases.txt", "proofs/interpret"];
        assert_eq!(sees, expected);
        assert_eq!(step.inputs[&slice], From::Step(print));
        assert_eq!(step.inputs["proofs/cases.txt"], From::File(file(cases)));
        assert!(plan.aims().last().unwrap().needs.contains(&id));
    }
    // A run that only wants the package takes it from the very same step, and has the interpreter run nothing.
    let printed = plan.step(print).cloned().unwrap();
    printing.cases = None;
    let mut plan = Plan::new();
    plan.add(&crates, &PROVE, &logic(), &tools(), Some(&printing))
        .unwrap();
    assert!(plan.steps().any(|it| *it.1 == printed));
    assert!(plan.steps().all(|it| it.1.kind != Kind::Answers));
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
        let own = more.each_ref().map(|it| format!("crates/a/{it}"));
        inputs.filter(|it| own.contains(it)).count()
    };
    assert_eq!(seen(&[both.clone(), program("b")], &PROVE), 0);
    assert_eq!(seen(&[both.clone()], &Mode::Tests), 0);
    // The interface, bodies, theorem and the verdict inputs that remain after
    // `--untracked` stops transitive source expansion.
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
        "specs/It.antt=crates/a/specs/specs/It.antt"
    ));
    assert!(has(
        "a.contracts",
        "Lemmas/lemmas/It.antt=crates/a/lemmas/lemmas/It.antt"
    ));
    assert!(has(
        "a.theorem",
        "proofs/It.antt=crates/a/proofs/proofs/It.antt"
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
            let is_program = it.outputs == ["proofs/b"];
            let is_fast =
                ["-O3", "--whole-program"].map(|word| it.command.iter().any(|it| it == word));
            assert_eq!(is_fast, [wanted && is_program; 2], "{}", it.name());
        }
        // Without the executable, the program isn't proven.
        let needs = &plan.aims()[plan.newest()].needs;
        assert!(
            needs
                .iter()
                .any(|it| plan.step(*it).unwrap().outputs == ["proofs/b"])
        );
    }
}

#[test]
fn o3_diagnostics_reach_verdict_and_build() {
    let mut plan = Plan::new().o3_options(true, true);
    plan.add(
        &stacked(&[library("a"), program("b")]),
        &Mode::Prove {
            executable: Some(Level::O3),
        },
        &logic(),
        &tools(),
        None,
    )
    .unwrap();
    let executable = step(&plan, "b.executable");
    assert!(
        executable
            .command
            .windows(4)
            .any(|it| { it == ["-O3", "--whole-program", "--notes", "--no-fallback"] })
    );

    let mut plan = Plan::new().o3_options(true, true);
    plan.add(
        &stacked(&[program("b")]),
        &Mode::Unproved,
        &logic(),
        &tools(),
        None,
    )
    .unwrap();
    let build = plan
        .steps()
        .find(|(_, step)| step.kind == Kind::Build)
        .unwrap()
        .1;
    assert!(
        build
            .command
            .windows(4)
            .any(|it| { it == ["-O3", "--notes", "--no-fallback", "--crate-name"] })
    );
    assert!(!build.command.contains(&"--whole-program".to_owned()));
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
            ["cases/0.txt", "cases/1.txt", "programs/0", "programs/1"]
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
                paths.any(|path| path.starts_with("proofs/record.")),
                has_record,
                "{root} {mode:?} {kind:?}"
            );
        }
    }
}
