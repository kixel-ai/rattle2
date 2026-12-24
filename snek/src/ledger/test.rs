use super::*;
use crate::explain::record;
use crate::plan::{Crate, From, Level, Mode, Plan, Step};
use crate::session::{Policy, State};
use crate::simulate::{
    Random, World, file, library, logic, plan, printing, program, stacked, tools,
};
use alloc::string::ToString;

const PROVE: Mode = Mode::Prove { executable: None };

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
        assert!(matches!(&all[name], Standing::Conditional(it) if it.axioms().is_none()));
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
    assert!(matches!(proven, Some(Standing::Conditional(it)) if it.axioms().is_some()));
    assert_eq!(joined(None), Some(Standing::Unproved));
}

#[test]
fn nothing_but_whole_proofs_makes_a_claim_proven() {
    let whole = plan(&[library("a"), program("c")], &PROVE);
    let aim = whole.aims().last().unwrap();
    let mut world = World::default();
    let session = world.run(&whole, Policy::Reuse, 3, &mut Random(1));
    assert!(matches!(settle(&session, aim), Standing::Proven(_)));
    // Without any one of its steps, or with none. Only printing reads a program's own interface.
    for index in 0..aim.needs.len() {
        let name = whole.step(aim.needs[index]).unwrap().name();
        let mut lacking = aim.clone();
        lacking.needs.remove(index);
        let is_good = settle(&session, &lacking).is_good();
        assert_eq!(is_good, name == "c.interface", "{name}");
    }
    let mut empty = aim.clone();
    empty.needs.clear();
    assert!(!settle(&session, &empty).is_good());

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
        assert!(settle(&session, &lying).is_good());
        lying.claim = Claim::Proven { mir: None };
        assert!(!settle(&session, &lying).is_good(), "{mode:?}");
    }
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
fn after(world: &mut World, mode: &Mode, before: &[Crate], now: &[Crate]) -> Standing {
    let ran = plan(before, mode);
    let session = world.run(&ran, Policy::Reuse, 3, &mut Random(1));
    let aim = ran.aims().last().unwrap();
    let was = settle(&session, aim).was().unwrap();
    let only = match mode {
        Mode::Trial { only } => only.clone(),
        _ => Vec::new(),
    };
    let record = record(&session, aim, was, only, None, false);
    let plan = plan(now, mode);
    let session = world.run(&plan, Policy::OnlyLook, 3, &mut Random(1));
    standing(&session, plan.aims().last().unwrap(), Some(&record))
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
        assert!(after(&mut world, &mode, &crates, &crates).is_good());
        let mut edited = crates.clone();
        edited[1]
            .files
            .insert("proofs/lib/f.antt".to_owned(), file("another"));
        let Standing::Stale(stale) = after(&mut world, &mode, &crates, &edited) else {
            panic!("{mode:?}")
        };
        assert_eq!(
            (stale.was(), stale.changed()),
            (expected, &["/crates/b/proofs/lib/f.antt".to_owned()][..])
        );
        assert!(stale.step().starts_with("b"));
    }
    // One that failed did so for the inputs that are there.
    let mut world = World::default();
    world.failing.insert("b.theorem".to_owned());
    let Standing::Failed { steps, .. } = after(&mut world, &PROVE, &crates, &crates) else {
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
        standing(&session, &plan.aims()[0], None)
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
        standing(&session, &plan.aims()[0], Some(&record)),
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
    assert!(matches!(settle(&session, proven), Standing::Proven(_)));
    assert_eq!(settle(&session, answered), Standing::Answered);
    let mut world = World::default();
    world.failing.insert("a.typing".to_owned());
    let session = world.run(&plan, Policy::Reuse, 3, &mut Random(1));
    assert!(!settle(&session, answered).is_good());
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
                .contains("there are mir, x86_64-linux and trial")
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
