use super::*;
use crate::explain::record;
use crate::plan::{Crate, Foreign, From, Level, Mode, Plan, Step};
use crate::session::{Policy, State};
use crate::simulate::{
    Random, World, file, foreign, library, logic, plan, printing, program, stacked, tools,
};
use alloc::collections::BTreeSet;
use alloc::string::ToString;
use alloc::vec;

const PROVE: Mode = Mode::Prove { executable: None };

fn settled(session: &Session<'_>, aim: &Aim) -> Standing {
    super::settle(session, aim).unwrap_or_else(|_| Standing::rejected())
}

fn known(session: &Session<'_>, aim: &Aim, record: Option<&Record>) -> Standing {
    super::standing(session, aim, record).unwrap_or_else(|_| Standing::rejected())
}

#[test]
fn proof_flag_lists_match_the_rattle_ledger() {
    const COMMAND: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../rattle/snek_ledger/src/command.rt"
    ));
    // The words that each of its functions knows, by the constants that it compares with.
    let known = |function: &str| -> BTreeSet<&str> {
        let (_, body) = COMMAND.split_once(&format!("fn {function}(")).unwrap();
        let (body, _) = body.split_once("\n}").unwrap();
        let names = body.split("word == ").skip(1);
        names
            .map(|it| {
                let (name, _) = it.split_once('.').unwrap();
                let (_, value) = COMMAND.split_once(&format!("const {name}: ")).unwrap();
                value.split('"').nth(1).unwrap()
            })
            .collect()
    };
    let options = &known("names_files") | &known("is_setting");
    assert_eq!(options, BTreeSet::from(OPTIONS));
    assert_eq!(known("is_assuming"), BTreeSet::from(ASSUMING));
    // Each option that it names is in one of those.
    assert_eq!(
        COMMAND.matches("pub const AN_").count(),
        OPTIONS.len() + ASSUMING.len()
    );
}

#[test]
fn malformed_claims_name_their_ledger_rejection() {
    let whole = plan(&[library("a"), program("c")], &PROVE);
    let mut world = World::default();
    let session = world.run(&whole, Policy::Reuse, 3, &mut Random(1));
    let aim = whole.aims().last().unwrap();

    let mut empty = aim.clone();
    empty.needs.clear();
    assert!(matches!(
        super::settle(&session, &empty),
        Err(LedgerRejection::EmptyNeeds { .. })
    ));

    let kept = aim.clone();
    let kept_id = kept.needs[0];
    let mut kept_step = whole.step(kept_id).unwrap().clone();
    kept_step.kept = Some("proofs/cache".to_owned());
    let kept_plan = whole.replaced(kept_id, kept_step);
    let kept_session = world.run(&kept_plan, Policy::Reuse, 3, &mut Random(1));
    assert!(matches!(
        super::settle(&kept_session, &kept),
        Err(LedgerRejection::Kept { .. })
    ));

    let theorem = aim
        .needs
        .iter()
        .copied()
        .find(|id| whole.step(*id).unwrap().kind == Kind::Theorem)
        .unwrap();
    let mut unknown_step = whole.step(theorem).unwrap().clone();
    unknown_step.command.push("--not-a-proof-option".to_owned());
    let unknown_plan = whole.replaced(theorem, unknown_step);
    let unknown_session = world.run(&unknown_plan, Policy::Reuse, 3, &mut Random(1));
    assert!(matches!(
        super::settle(&unknown_session, aim),
        Err(LedgerRejection::UnknownOption { flag, .. }) if flag == "--not-a-proof-option"
    ));

    let mut other_step = whole.step(theorem).unwrap().clone();
    other_step.command[1] = "trial".to_owned();
    let other_plan = whole.replaced(theorem, other_step);
    let other_session = world.run(&other_plan, Policy::Reuse, 3, &mut Random(1));
    assert!(matches!(
        super::settle(&other_session, aim),
        Err(LedgerRejection::NotAProof { command, .. }) if command == "stdlib/rattle trial"
    ));

    let mut stranger = aim.clone();
    stranger.needs.push(StepId(usize::MAX));
    // It never ran, which `rests_on_proofs` refuses by itself too.
    assert!(!super::settle(&session, &stranger).unwrap().is_good());
    assert_eq!(
        rests_on_proofs(&session, &stranger),
        Err(LedgerRejection::UnknownStep { id: usize::MAX })
    );

    let bodies = aim
        .needs
        .iter()
        .copied()
        .find(|id| whole.step(*id).unwrap().kind == Kind::Bodies)
        .unwrap();
    let mut no_bodies = aim.clone();
    no_bodies.needs.retain(|id| *id != bodies);
    assert!(matches!(
        super::settle(&session, &no_bodies),
        Err(LedgerRejection::MissingStep { kind: "Bodies", .. })
    ));

    let mut unclosed = aim.clone();
    let dependency = unclosed
        .needs
        .iter()
        .copied()
        .find(|id| whole.step(*id).unwrap().kind == Kind::Interface)
        .unwrap();
    unclosed.needs.retain(|id| *id != dependency);
    assert!(matches!(
        super::settle(&session, &unclosed),
        Err(LedgerRejection::UnclosedInput { .. })
    ));

    let mut missing = aim.clone();
    if let Claim::Proven { mir } = &mut missing.claim {
        *mir = Some((theorem, "proofs/missing.mir".to_owned()));
    } else {
        panic!("program proof claim");
    }
    assert!(matches!(
        super::settle(&session, &missing),
        Err(LedgerRejection::MissingOutput { output, .. }) if output == "proofs/missing.mir"
    ));
}

fn trial(only: &[&str]) -> Mode {
    Mode::Trial {
        only: only.iter().map(|it| (*it).to_owned()).collect(),
    }
}

#[test]
fn only_a_proof_says_proven() {
    let mut world = World::default();
    let crates = [library("a"), library("b")];
    let program = [library("a"), program("c")];
    let mut last = |crates: &[Crate], mode: &Mode| {
        let plan = plan(crates, mode);
        let folder = &crates.last().unwrap().folder;
        world
            .standings(&plan, Policy::Reuse)
            .remove(folder)
            .unwrap()
    };
    assert!(matches!(last(&crates, &PROVE), Standing::Proven(it) if it.mir().is_none()));
    assert!(matches!(last(&program, &PROVE), Standing::Proven(it) if it.mir().is_some()));
    assert!(matches!(
        last(
            &program,
            &Mode::Prove {
                executable: Some(Level::Default)
            }
        ),
        Standing::Proven(_)
    ));
    // Even right after a proof of the same crates.
    assert!(matches!(last(&crates, &Mode::Tests), Standing::Tested(_)));
    assert!(matches!(last(&crates, &trial(&[])), Standing::Trial(it) if it.only().is_empty()));
    assert!(
        matches!(last(&crates, &trial(&["b::f", "b::g"])), Standing::Trial(it) if it.only() == ["b::f", "b::g"])
    );
    assert_eq!(last(&program, &Mode::Unproved), Standing::Unproved);
    assert_eq!(last(&program, &Mode::Foreign), Standing::Unproved);
}

#[test]
fn what_rests_on_foreign_code_never_says_proven() {
    let mut world = World::default();
    let mut foreign = library("a");
    foreign.is_foreign = true;
    let mut standings =
        |crates: &[Crate], mode: &Mode| world.standings(&plan(crates, mode), Policy::Reuse);
    // Neither do the crates above it.
    let all = standings(&[library("z"), foreign.clone(), library("b")], &PROVE);
    assert!(matches!(all["rattle/z"], Standing::Proven(_)));
    for name in ["rattle/a", "rattle/b"] {
        assert!(
            matches!(&all[name], Standing::Conditional(it) if it.list().is_none() && it.foreign() == ["a"])
        );
        assert_eq!(all[name].was(), Some(Was::Conditional));
    }
    // One that comes after it in a list and doesn't use it isn't above it.
    let mut plan = Plan::new();
    let mut crates = stacked(&[foreign.clone(), library("other"), program("c")]);
    crates[1].below.clear();
    plan.add(&crates, &PROVE, &logic(), &tools(), None).unwrap();
    let all = world.standings(&plan, Policy::Reuse);
    assert!(matches!(all["rattle/other"], Standing::Proven(_)));
    let mut joined = |axioms| {
        let image = file("image");
        let crates = [foreign.clone(), program("c")];
        let plan = crate::simulate::plan(&crates, &Mode::Joined { image, axioms });
        world.standings(&plan, Policy::Reuse).remove("rattle/c")
    };
    let proven = joined(Some(["a".to_owned()].into()));
    assert!(matches!(proven, Some(Standing::Conditional(it)) if it.list().is_some()));
    assert_eq!(joined(None), Some(Standing::Unproved));
}

/// A program that says which foreign code it has, and which axioms it takes.
fn declared(edit: impl FnOnce(&mut Foreign)) -> Mode {
    let mut foreign = foreign();
    edit(&mut foreign);
    Mode::Linked(foreign)
}

fn calling() -> [Crate; 2] {
    let mut below = library("a");
    below.is_foreign = true;
    [below, program("c")]
}

#[test]
fn declared_foreign_code_is_conditional_and_any_edit_of_it_stale() {
    let mode = declared(|_| {});
    let mut world = World::default();
    let good = after(&mut world, &mode, &calling(), &mode, &calling());
    assert!(
        matches!(&good, Standing::Conditional(it) if it.list().is_some()),
        "{good:?}"
    );

    let source = |name: &'static str| {
        declared(move |it| {
            it.sources.insert(name.to_owned(), file("edited"));
        })
    };
    let axioms = declared(|it| it.axioms.1 = Some(file("edited")));
    for (edited, step, changed) in [
        (source("native/udp.c"), "c.image", "native/udp.c"),
        (source("image.sh"), "c.image", "image.sh"),
        (source("native/new.c"), "c.image", "native/new.c"),
        (
            declared(|it| it.sources.remove("native/udp.c").map_or((), |_| ())),
            "c.image",
            "native/udp.c",
        ),
        (axioms, "c.axioms", "crates/c/list.axioms"),
        (
            declared(|it| it.axioms.1 = None),
            "c.axioms",
            "crates/c/list.axioms",
        ),
        (declared(|it| it.stack += 1), "c.executable", "the command"),
    ] {
        let mut world = World::default();
        let standing = after(&mut world, &mode, &calling(), &edited, &calling());
        let Standing::Stale(stale) = &standing else {
            panic!("{changed}: {standing:?}")
        };
        assert_eq!(
            (stale.was(), stale.step(), stale.changed()),
            (Was::Conditional, step, &[changed.to_owned()][..])
        );
    }
    // The declarations in Rattle, which decide what Rattle writes for the link too.
    let mut crates = calling();
    crates[0]
        .files
        .insert("src/lib.rt".to_owned(), file("edited"));
    let mut world = World::default();
    let standing = after(&mut world, &mode, &calling(), &mode, &crates);
    assert!(matches!(standing, Standing::Stale(_)), "{standing:?}");
}

#[test]
fn a_proof_whose_foreign_code_or_axioms_fail_shows_nothing() {
    let plan = plan(&calling(), &declared(|_| {}));
    for name in [
        "c.image",
        "c.axioms",
        "c.executable",
        "c.imports",
        "a.shims",
        "a.typing",
    ] {
        let mut world = World::default();
        world.failing.insert(name.to_owned());
        let standing = world.standings(&plan, Policy::Reuse).remove("rattle/c");
        assert!(matches!(standing, Some(Standing::Failed { .. })), "{name}");
        // Nor does the cache, once one of them is gone from there.
        let standing = world.standings(&plan, Policy::OnlyLook).remove("rattle/c");
        assert_eq!(standing, Some(Standing::Unknown), "{name}");
    }
    // The same steps make nothing proven without a condition.
    let mut world = World::default();
    let session = world.run(&plan, Policy::Reuse, 3, &mut Random(1));
    let mut lying = plan.aims().last().unwrap().clone();
    assert!(settled(&session, &lying).is_good());
    lying.claim = Claim::Proven { mir: None };
    assert!(!settled(&session, &lying).is_good());
}

#[test]
fn only_the_list_of_a_verdict_names_its_axioms() {
    let list = "this verdict is conditional\n\naxiom a::f, of the symbol `f`\n    // axiom z\n    fn f();\n\naxiom <a::T as Drop>::drop, of the symbol `g`\n";
    let with = |list: &str| {
        Standing::Conditional(Conditional {
            foreign: ["a".to_owned()].into(),
            axioms: Vec::new(),
            list: Some(file(list)),
        })
    };
    let Ok(Standing::Conditional(named)) = with(list).named(list) else {
        panic!()
    };
    assert_eq!(named.axioms(), ["a::f", "<a::T as Drop>::drop"]);
    let written = serde_json::to_string(&Standing::Conditional(named)).unwrap();
    assert!(
        written
            .starts_with("{\"status\":\"conditional\",\"foreign\":[\"a\"],\"axioms\":[\"a::f\","),
        "{written}"
    );
    assert_eq!(with("another").named(list), Err(NotItsList));
    assert_eq!(with("no axiom").named("no axiom"), Err(NotItsList));
    assert_eq!(Standing::Unproved.named(list), Err(NotItsList));
}

#[test]
fn nothing_but_whole_proofs_makes_a_claim_proven() {
    let whole = plan(&[library("a"), program("c")], &PROVE);
    let aim = whole.aims().last().unwrap();
    let mut world = World::default();
    let session = world.run(&whole, Policy::Reuse, 3, &mut Random(1));
    assert!(matches!(settled(&session, aim), Standing::Proven(_)));
    // Without any one of its steps, or with none. Only printing reads a program's own interface.
    for index in 0..aim.needs.len() {
        let name = whole.step(aim.needs[index]).unwrap().name();
        let mut lacking = aim.clone();
        lacking.needs.remove(index);
        let is_good = settled(&session, &lacking).is_good();
        assert_eq!(is_good, name == "c.interface", "{name}");
    }
    let mut empty = aim.clone();
    empty.needs.clear();
    assert!(!settled(&session, &empty).is_good());

    // A plan that claims a proof from steps of another kind.
    for mode in [trial(&[]), trial(&["f", "g"]), Mode::Tests, Mode::Unproved] {
        let last = if mode == Mode::Unproved {
            program("c")
        } else {
            library("c")
        };
        let other = plan(&[library("a"), last], &mode);
        let session = world.run(&other, Policy::Reuse, 3, &mut Random(1));
        let mut lying = other.aims().last().unwrap().clone();
        assert!(settled(&session, &lying).is_good());
        lying.claim = Claim::Proven { mir: None };
        assert!(!settled(&session, &lying).is_good(), "{mode:?}");
    }
}

#[test]
fn a_library_needs_each_step_of_its_own_and_no_foreign_one() {
    let libraries = plan(&[library("a"), library("b")], &PROVE);
    let mut world = World::default();
    let session = world.run(&libraries, Policy::Reuse, 3, &mut Random(1));
    let aim = libraries.aims().last().unwrap();
    assert!(settled(&session, aim).is_good());
    for name in ["b.bodies", "b.contracts", "b.theorem", "b.typing"] {
        let mut lacking = aim.clone();
        let is_other = |id: &StepId| libraries.step(*id).unwrap().name() != name;
        lacking.needs.retain(is_other);
        assert_eq!(lacking.needs.len() + 1, aim.needs.len());
        assert!(!settled(&session, &lacking).is_good(), "{name}");
    }

    // The shims of a crate read no more than its proof does.
    let calling = plan(&calling(), &declared(|_| {}));
    let session = world.run(&calling, Policy::Reuse, 3, &mut Random(1));
    let mut lying = calling.aims().last().unwrap().clone();
    let is_own = |id: &StepId| calling.step(*id).unwrap().crate_name == "a";
    lying.needs.retain(is_own);
    let foreign = Vec::new();
    let axioms = None;
    lying.claim = Claim::Conditional { foreign, axioms };
    assert!(settled(&session, &lying).is_good());
    lying.claim = Claim::Proven { mir: None };
    assert!(!settled(&session, &lying).is_good());
    let is_shims = |id: &StepId| calling.step(*id).unwrap().kind == Kind::Shims;
    lying.needs.retain(|id| !is_shims(id));
    assert!(settled(&session, &lying).is_good());
}

#[test]
fn what_a_step_runs_says_whether_it_is_a_proof() {
    let (libraries, program) = ([library("a"), library("b")], [library("a"), program("c")]);
    let joined = Mode::Joined {
        image: file("image"),
        axioms: Some(["a".to_owned()].into()),
    };
    let o3 = Mode::Prove {
        executable: Some(Level::O3),
    };
    let original = crate::simulate::toolchain();
    let mut changed = original.clone();
    changed.worker = file("another worker");
    let mut theorem = None;
    for (crates, mode) in [
        (&libraries, &PROVE),
        (&program, &o3),
        (&libraries, &Mode::Tests),
        (&program, &joined),
        (&libraries, &trial(&["f"])),
    ] {
        for (_, step) in plan(crates, mode).steps() {
            let takes_axioms = step.command.iter().any(|it| it == "--axiom");
            assert_eq!(
                original.digest(step) == changed.digest(step),
                step.kind.proof().is_some() || step.command[0] == "axioms",
                "{step:?}"
            );
            assert_eq!(
                check_proof(step, true).is_ok(),
                step.kind.proof().is_some(),
                "{step:?}"
            );
            assert_eq!(
                check_proof(step, false).is_ok(),
                step.kind.proof().is_some() && !takes_axioms,
                "{step:?}"
            );
            // Under the name of a theorem, a trial is still none.
            if step.kind == Kind::Trial {
                let kind = Kind::Theorem;
                let named = Step {
                    kind,
                    ..step.clone()
                };
                assert!(check_proof(&named, true).is_err());
            }
            if step.kind == Kind::Theorem {
                theorem = Some(step.clone());
            }
        }
    }
    let theorem = theorem.unwrap();
    for word in [
        "--trial",
        "--no-callees",
        "--only",
        "--unproved",
        "--new",
        "-",
    ] {
        let mut other = theorem.clone();
        other.command.push(word.to_owned());
        assert!(check_proof(&other, true).is_err(), "{word}");
    }
    let mut other = theorem.clone();
    other.command[0] = "bash".to_owned();
    assert!(check_proof(&other, true).is_err());
}

#[test]
fn no_step_of_a_proof_starts_from_what_an_earlier_run_left() {
    for (crates, mode) in [
        (&[library("a"), program("c")], &PROVE),
        (&calling(), &declared(|_| {})),
    ] {
        let whole = plan(crates, mode);
        for id in &whole.aims().last().unwrap().needs {
            let mut step = whole.step(*id).unwrap().clone();
            step.kept = Some("proofs/cache".to_owned());
            let other = whole.replaced(*id, step);
            let mut world = World::default();
            let session = world.run(&other, Policy::Reuse, 3, &mut Random(1));
            let standing = settled(&session, other.aims().last().unwrap());
            assert!(!standing.is_good(), "{standing:?}");
        }
    }
}

#[test]
fn a_claim_names_a_file_of_its_own_steps() {
    let plan = plan(&[library("a"), program("c")], &PROVE);
    let mut world = World::default();
    let session = world.run(&plan, Policy::Reuse, 3, &mut Random(1));
    let [below, program] = plan.aims() else {
        panic!()
    };
    let mut lying = below.clone();
    assert!(settled(&session, &lying).is_good());
    lying.claim = program.claim.clone();
    assert!(!settled(&session, &lying).is_good());
}

#[test]
fn a_failed_theorem_below_a_finished_crate_leaves_it_unproven() {
    let plan = plan(&[library("a"), library("b"), program("c")], &PROVE);
    for failing in ["a.theorem", "a.typing"] {
        let mut world = World::default();
        world.failing.insert(failing.to_owned());
        let standings = world.standings(&plan, Policy::Reuse);
        assert!(
            world.ran.iter().any(|it| it == "c.theorem"),
            "the later crates still ran"
        );
        assert!(standings.values().all(|it| !it.is_good()), "{standings:?}");
        let Standing::Failed { steps, blocked } = &standings["rattle/b"] else {
            panic!()
        };
        assert_eq!(steps, &[failing]);
        assert_eq!(blocked.is_empty(), failing == "a.typing");
        // What did pass is there the next time, and still proves nothing.
        assert!(
            world
                .standings(&plan, Policy::Reuse)
                .values()
                .all(|it| !it.is_good())
        );
        assert_eq!(world.ran, [failing]);
        assert!(
            world
                .standings(&plan, Policy::OnlyLook)
                .values()
                .all(|it| *it == Standing::Unknown)
        );
    }
}

/// What a status says after a run and then an edit.
fn after(world: &mut World, mode: &Mode, before: &[Crate], new: &Mode, now: &[Crate]) -> Standing {
    let ran = plan(before, mode);
    let session = world.run(&ran, Policy::Reuse, 3, &mut Random(1));
    let aim = ran.aims().last().unwrap();
    let was = settled(&session, aim).was().unwrap();
    let only = match mode {
        Mode::Trial { only } => only.clone(),
        _ => Vec::new(),
    };
    let record = record(&session, aim, was, only, None, false);
    let plan = plan(now, new);
    let session = world.run(&plan, Policy::OnlyLook, 3, &mut Random(1));
    known(&session, plan.aims().last().unwrap(), Some(&record))
}

#[test]
fn an_edit_makes_it_stale_and_says_what_changed() {
    let crates = [library("a"), library("b")];
    for (mode, expected) in [
        (PROVE, Was::Proven),
        (Mode::Tests, Was::Tested),
        (trial(&[]), Was::Trial),
    ] {
        let mut world = World::default();
        assert!(after(&mut world, &mode, &crates, &mode, &crates).is_good());
        let mut edited = crates.clone();
        edited[1]
            .files
            .insert("proofs/lib/f.antt".to_owned(), file("another"));
        let Standing::Stale(stale) = after(&mut world, &mode, &crates, &mode, &edited) else {
            panic!("{mode:?}")
        };
        assert_eq!(
            (stale.was(), stale.changed()),
            (expected, &["crates/b/proofs/lib/f.antt".to_owned()][..])
        );
        assert!(stale.step().starts_with("b"));
    }
    // One that failed did so for the inputs that are there.
    let mut world = World::default();
    world.failing.insert("b.theorem".to_owned());
    let Standing::Failed { steps, .. } = after(&mut world, &PROVE, &crates, &PROVE, &crates) else {
        panic!()
    };
    assert_eq!(steps, ["b.theorem"]);
}

#[test]
fn a_status_without_a_run_here_is_what_the_cache_shows() {
    let plan = plan(&[library("a")], &PROVE);
    let mut world = World::default();
    let look = |world: &mut World| {
        let session = world.run(&plan, Policy::OnlyLook, 1, &mut Random(1));
        known(&session, &plan.aims()[0], None)
    };
    assert_eq!(look(&mut world), Standing::Unknown);
    world.standings(&plan, Policy::Reuse);
    assert!(matches!(look(&mut world), Standing::Proven(_)));
    // A record can only name what was, and never makes anything proven.
    world.cache.clear();
    let record = Record {
        was: Was::Proven,
        only: Vec::new(),
        steps: Vec::new(),
    };
    let session = world.run(&plan, Policy::OnlyLook, 1, &mut Random(1));
    assert!(matches!(
        known(&session, &plan.aims()[0], Some(&record)),
        Standing::Stale(_)
    ));
}

#[test]
fn answers_need_the_proof() {
    let mut plan = Plan::new();
    let crates = crate::simulate::stacked(&[library("a"), program("c")]);
    let (logic, tools) = (crate::simulate::logic(), crate::simulate::tools());
    plan.add(&crates, &PROVE, &logic, &tools, Some(&printing()))
        .unwrap();
    let mut world = World::default();
    let session = world.run(&plan, Policy::Reuse, 3, &mut Random(1));
    let [.., proven, answered] = plan.aims() else {
        panic!()
    };
    assert!(matches!(settled(&session, proven), Standing::Proven(_)));
    assert_eq!(settled(&session, answered), Standing::Answered);
    let mut world = World::default();
    world.failing.insert("a.typing".to_owned());
    let session = world.run(&plan, Policy::Reuse, 3, &mut Random(1));
    assert!(!settled(&session, answered).is_good());
    let is_step = |it: &Step| it.name() == "c.f_cases.answers";
    let id = plan.steps().find(|it| is_step(it.1)).unwrap();
    assert_eq!(*session.state(id.0), State::Blocked);
    assert!(id.1.inputs.values().any(|it| matches!(it, From::Step(_))));
}

#[test]
fn an_unknown_target_is_refused() {
    for target in Target::ALL {
        assert_eq!(target.to_string().parse(), Ok(target));
    }
    for name in ["", "MIR", "wasm32", "aarch64-linux", "x86_64-linux "] {
        let refused = name.parse::<Target>().unwrap_err();
        assert!(
            refused
                .to_string()
                .contains("there are mir, x86_64-linux, mir2llvm-hosted and trial")
        );
    }
}

#[test]
fn it_is_written_as_what_it_is() {
    let written = |it: &Standing| serde_json::to_string(it).unwrap();
    let mir = Some(file("mir"));
    assert_eq!(
        written(&Standing::Proven(Proven { mir })),
        std::format!("{{\"status\":\"proven\",\"mir\":\"{}\"}}", file("mir"))
    );
    for (only, expected) in [
        (&[][..], "{\"status\":\"trial\"}"),
        (&["f", "g"], "{\"status\":\"trial\",\"only\":[\"f\",\"g\"]}"),
    ] {
        let only = only.iter().map(|it| (*it).to_owned()).collect();
        assert_eq!(written(&Standing::Trial(Trial { only })), expected);
    }
    assert_eq!(written(&Standing::Unproved), "{\"status\":\"unproved\"}");
}

#[test]
fn a_library_that_calls_c_for_a_proven_body_is_conditional() {
    let list = Digest::of(b"list");
    let axioms = ["raw::f", "raw::g"].map(ToOwned::to_owned).to_vec();
    let proven = Standing::Proven(Proven { mir: Some(list) });
    let Standing::Conditional(it) = proven.with_imports(axioms.clone(), list) else {
        panic!()
    };
    assert_eq!(it.foreign(), ["raw"]);
    assert_eq!((it.axioms(), it.list()), (&axioms[..], Some(list)));
    // Nothing gets any better by it.
    let failed = Standing::Failed {
        steps: Vec::new(),
        blocked: Vec::new(),
    };
    for it in [Standing::Unknown, failed] {
        assert_eq!(it.clone().with_imports(axioms.clone(), list), it);
    }
}

/// Each step still passes and says the same, and only where one file of it came from is a lie.
#[test]
fn a_test_runs_the_library_that_was_proved() {
    for name in ["a", "b"] {
        let both = stacked(&[library("a"), library("b")]);
        let crates = &both[..if name == "a" { 1 } else { 2 }];
        let whole = plan(crates, &Mode::Tests);
        let claim = whole.aims().last().unwrap();
        let mut world = World::default();
        let honest = world.run(&whole, Policy::Reuse, 3, &mut Random(1));
        assert!(matches!(settled(&honest, claim), Standing::Tested(_)));
        let stem = format!("proofs/{name}-tests");
        let harness = format!("proofs/{name}_harness");
        let named = |kind: Kind, stem: &str, end: &str| {
            let output = format!("{stem}.{end}");
            let found = whole
                .steps()
                .find(|it| it.1.kind == kind && it.1.outputs.contains(&output));
            found.unwrap_or_else(|| panic!("nothing writes {output}")).0
        };
        let bodies = named(Kind::Bodies, &harness, "rtb");
        let theorem = named(Kind::Theorem, &harness, "theorem");
        let front = named(Kind::Interface, &harness, "rti");
        let listed = named(Kind::TestList, &stem, "test-list");
        let test = whole.steps().find(|it| it.1.kind == Kind::Test).unwrap().0;
        let verdict = claim.needs.iter().copied().find(|id| {
            let it = whole.step(*id).unwrap();
            it.kind == Kind::Verdict && it.inputs.contains_key(&format!("{harness}.rtb"))
        });
        let cuts = [
            (test, format!("{stem}.test-list")),
            (front, format!("{stem}.rti")),
            (front, format!("{stem}.rtc")),
            (bodies, format!("{stem}.rti")),
            (theorem, format!("{stem}.rtc")),
            (theorem, format!("{stem}.contracts")),
            (verdict.unwrap(), format!("{stem}.rtb")),
            (verdict.unwrap(), format!("{stem}.typing")),
            (verdict.unwrap(), format!("{harness}.rtb")),
            (listed, format!("crates/{name}/src/lib.rt")),
        ];
        for (id, path) in cuts {
            let mut step = whole.step(id).unwrap().clone();
            let from = step.inputs.get_mut(&path);
            let from = from.unwrap_or_else(|| {
                panic!("{} doesn't read {path}", whole.step(id).unwrap().name())
            });
            *from = From::File(file("another"));
            let lying = whole.replaced(id, step);
            let session = World::default().run(&lying, Policy::Reuse, 3, &mut Random(1));
            let said = super::settle(&session, lying.aims().last().unwrap());
            assert!(
                matches!(
                    said,
                    Err(LedgerRejection::MissingStep { .. }
                        | LedgerRejection::UnclosedInput { .. }
                        | LedgerRejection::NotAProof { .. })
                ),
                "{path}: {said:?}"
            );
        }
    }
}
/// The steps that only pass on or wrap what another made can say that and do something else.
#[test]
fn a_test_runs_what_was_listed_and_built() {
    let both = stacked(&[library("a"), library("b")]);
    for is_hosted in [false, true] {
        let mut whole = Plan::new().for_hosted(is_hosted);
        whole
            .add(&both, &Mode::Tests, &logic(), &tools(), None)
            .unwrap();
        let says = |plan: &Plan| {
            let session = World::default().run(plan, Policy::Reuse, 3, &mut Random(1));
            super::settle(&session, plan.aims().last().unwrap())
        };
        assert!(matches!(says(&whole), Ok(Standing::Tested(_))));
        let mut outputs = vec!["b-tests.test-list"];
        if is_hosted {
            outputs.extend([
                "b_harness",
                "b_harness.whole",
                "b_harness.hosted.json",
                "b_harness.joined.json",
                "b_harness.proven.json",
            ]);
        }
        for output in outputs {
            let output = format!("proofs/{output}");
            let made = whole.steps().find(|it| it.1.outputs.contains(&output));
            let (id, step) = made.unwrap();
            // It reads all that it did, and copies another file to its output.
            let mut copied = step.clone();
            copied.command = ["copy-helper", "proofs/.other"].map(str::to_owned).into();
            copied
                .inputs
                .insert("proofs/.other".to_owned(), From::File(file("other")));
            let mut more = step.clone();
            more.inputs
                .insert("proofs/.other".to_owned(), From::File(file("other")));
            let mut another = step.clone();
            another.command.push("another".to_owned());
            for step in [copied, more, another] {
                let said = says(&whole.replaced(id, step));
                assert!(said.is_err(), "{output}: {said:?}");
            }
        }
    }
}

/// A crate can have the name of a step, and its tests count as those of any other.
#[test]
fn a_library_with_the_name_of_a_step_is_tested() {
    for name in ["interface", "test_list", "tests", "output"] {
        let plan = plan(&[library(name)], &Mode::Tests);
        let session = World::default().run(&plan, Policy::Reuse, 3, &mut Random(1));
        let said = super::settle(&session, plan.aims().last().unwrap());
        assert!(matches!(said, Ok(Standing::Tested(_))), "{name}: {said:?}");
    }
}
