//! A planner that lies to the compiled runner, about crates that Rattle proves for real. `rattle/test_runner.sh` runs these, as they need
//! the toolchain and that program.

use super::*;
use crate::Host;
use snek::session::State;
use std::fs;
use std::sync::MutexGuard;
use tempfile::TempDir;

const PROVE: Mode = Mode::Prove { executable: None };
const NEEDS: &str = "the native runner is required";

/// A library that is a program too, and a program that uses it. No module declares either `spare.rt`, so Rattle needs neither. The
/// library names its own in a string, so that it is not only of the program.
fn write(folder: &Path, inner: &str) {
    let auto = "pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic\n";
    let files = [
        (
            "lo-w/src/lib.rt",
            "pub mod inner;\npub const SPARE: &str = \"spare.rt\";\n",
        ),
        ("lo-w/src/inner.rt", inner),
        ("lo-w/src/main.rt", "fn main() -> u8 { 0 }\n"),
        ("lo-w/src/spare.rt", ""),
        ("lo-w/proofs/Lib.antt", auto),
        (
            "top/src/main.rt",
            "fn main() -> u8 { lo_w::inner::two() }\n",
        ),
        ("top/src/spare.rt", ""),
        ("top/proofs/Lib.antt", auto),
    ];
    for (path, text) in files {
        let path = folder.join(path);
        fs::create_dir_all(path.parent().expect("a folder")).expect("a new folder");
        fs::write(path, text).expect("a new file");
    }
}

const TWO: &str = "pub fn two() -> u8 { 2 }\n";

/// One at a time, as a process that another test starts can hold a new copy of the runner open, and then nothing may run it.
static TURN: Mutex<()> = Mutex::new(());

struct World {
    host: Host,
    disk: TempDir,
    _turn: MutexGuard<'static, ()>,
}

impl World {
    fn new(inner: &str) -> Self {
        let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        let disk = tempfile::tempdir().expect("a folder");
        write(disk.path(), inner);
        let host = Host::with(
            Repo::find().unwrap(),
            Policy::Reuse,
            &crate::Selection::default(),
            false,
            false,
        )
        .expect("the toolchain");
        assert!(host.runner.is_some(), "{NEEDS}");
        World { host, disk, _turn }
    }

    /// The first so many crates, as an honest planner reads them.
    fn crates(&self, count: usize) -> Vec<Crate> {
        let reader = crate::repo::Reader::Run(&self.host.store);
        let read = |name: &str| {
            let read = self.host.repo.read(&self.disk.path().join(name), reader);
            read.expect("a crate")
        };
        let mut crates: Vec<_> = ["lo-w", "top"][..count].iter().map(|it| read(it)).collect();
        if let Some(top) = crates.get_mut(1) {
            top.below = vec!["lo_w".to_owned()];
        }
        crates
    }

    fn plan(&self, told: &[Crate], mode: &Mode) -> (Plan, Asks) {
        let (mut plan, mut asks) = (Plan::new(), Asks::default());
        plan.add(told, mode, &self.host.logic, &self.host.tools, None)
            .expect("a plan");
        asks.note(&plan, told, mode, None).expect("its crates");
        (plan, asks)
    }

    /// The same plan with this step's input at the path that ends so, taken from the bytes that an honest run of it wrote and not from
    /// the step. Every step then does and says the same, and only where that file came from differs.
    fn cut(
        &self,
        plan: &Plan,
        asks: &Asks,
        action: Action,
        is_it: impl Fn(&Step) -> bool,
        end: &str,
    ) -> Plan {
        let session = Session::new(plan, self.host.toolchain.clone(), Policy::Reuse, 4);
        let folders = BTreeMap::new();
        let done = self
            .host
            .drive(session, action, asks, &folders, |_| Ok(None));
        let (session, ..) = done.expect("an answer");
        let (id, step) = plan.steps().find(|it| is_it(it.1)).expect("such a step");
        let mut step = step.clone();
        let (path, from) = step
            .inputs
            .iter_mut()
            .find(|it| it.0.ends_with(end))
            .expect("such an input");
        let snek::plan::From::Step(maker) = *from else {
            panic!("no step made {path}")
        };
        *from = snek::plan::From::File(session.outputs(maker).expect("outputs")[path]);
        plan.replaced(id, step)
    }

    /// What the runner says of the last claim, and whether all steps of it passed.
    fn says(&self, plan: &Plan, asks: &Asks, action: Action) -> (Verdict, bool) {
        let toolchain = self.host.toolchain.clone();
        let policy = Policy::Reuse;
        let session = Session::weighted(
            plan,
            toolchain,
            policy,
            drive::HEAVY.saturating_sub(1).max(1),
            drive::weight,
        );
        let folders = BTreeMap::new();
        let done = self
            .host
            .drive(session, action, asks, &folders, |_| Ok(None));
        let (session, printed, verdicts) = done.expect("an answer");
        // What `cargo test` shows of one that fails.
        for (id, text) in &printed.texts {
            println!("{}: {text}", plan.step(*id).expect("a step").name());
        }
        let last = plan.aims().last().expect("a claim");
        let has_passed =
            |it: &StepId| matches!(session.state(*it), State::Passed(_) | State::Reused(_));
        let has_passed = last.needs.iter().all(has_passed);
        let mut said = verdicts.expect(NEEDS).0;
        (said.pop().expect("a verdict"), has_passed)
    }
}

#[test]
#[ignore = "it needs the toolchain and the runner: rattle/test_runner.sh"]
fn an_honest_plan_is_believed() {
    let world = World::new(TWO);
    let (plan, asks) = world.plan(&world.crates(2), &PROVE);
    // Twice, as the second finds the receipts of the first.
    for _ in 0..2 {
        let (said, has_passed) = world.says(&plan, &asks, Action::Prove);
        assert!(
            has_passed && matches!(said, Verdict::Proven(Some(_))),
            "{said:?}"
        );
    }
    let session = Session::new(&plan, world.host.toolchain.clone(), Policy::OnlyLook, 1);
    let folders = BTreeMap::new();
    let done = world
        .host
        .drive(session, Action::Status, &asks, &folders, |_| Ok(None));
    let (session, _, verdicts) = done.expect("an answer");
    for (at, aim) in plan.aims().iter().enumerate() {
        let standing = snek::ledger::standing(&session, aim, None).expect("a standing");
        assert!(standing.is_good());
        let verdicts = verdicts.as_ref().expect(NEEDS);
        verdicts.agree(&plan, at, &standing).expect("the same");
        // It takes no other word for that of the runner.
        assert!(verdicts.agree(&plan, at, &Standing::Unknown).is_err());
    }
}

type Lie = (&'static str, fn(&World, &mut [Crate]));

#[test]
#[ignore = "it needs the toolchain and the runner: rattle/test_runner.sh"]
fn a_plan_for_other_crates_is_wrong() {
    let lies: [Lie; 5] = [
        ("omits a file of the library", |_, it| {
            it[0].files.remove("src/spare.rt").expect("a file");
        }),
        ("omits a file of the program", |_, it| {
            it[1].files.remove("src/spare.rt").expect("a file");
        }),
        ("says that only the program has a file", |_, it| {
            assert!(it[0].of_program.insert("src/spare.rt".to_owned()));
        }),
        ("swaps a hash of the library", |world, it| {
            let other = world.host.store.add_bytes(b"pub fn two() -> u8 { 3 }\n");
            it[0]
                .files
                .insert("src/inner.rt".to_owned(), other.expect("a file"));
        }),
        ("swaps a hash of the program", |world, it| {
            let other = world.host.store.add_bytes(b"fn main() -> u8 { 1 }\n");
            it[1]
                .files
                .insert("src/main.rt".to_owned(), other.expect("a file"));
        }),
    ];
    let world = World::new(TWO);
    for (what, lie) in lies {
        let mut told = world.crates(2);
        lie(&world, &mut told);
        let (plan, asks) = world.plan(&told, &PROVE);
        let (said, has_passed) = world.says(&plan, &asks, Action::Prove);
        // Rattle proves what the plan is of, so only the runner stands between that and a `proven`.
        assert!(has_passed, "{what}");
        assert_eq!(said, Verdict::Wrong, "{what}");
    }
    let mut told = world.crates(1);
    told[0].name = "lo_w_wrong".to_owned();
    let (plan, asks) = world.plan(&told, &PROVE);
    let (said, has_passed) = world.says(&plan, &asks, Action::Prove);
    assert!(has_passed);
    assert_eq!(said, Verdict::Wrong);
}

#[test]
#[ignore = "it needs the toolchain and the runner: rattle/test_runner.sh"]
fn an_edit_after_the_plan_is_wrong() {
    let world = World::new(TWO);
    let (plan, asks) = world.plan(&world.crates(2), &PROVE);
    write(world.disk.path(), "pub fn two() -> u8 { 4 }\n");
    let (said, has_passed) = world.says(&plan, &asks, Action::Prove);
    assert!(has_passed);
    assert_eq!(said, Verdict::Wrong);
}

#[test]
#[ignore = "it needs the toolchain and the runner: rattle/test_runner.sh"]
fn a_foreign_declaration_can_not_be_hidden() {
    let inner = "unsafe extern \"C\" { pub safe fn far() -> u8; }\npub fn two() -> u8 { 2 }\n";
    let world = World::new(inner);
    let mut told = world.crates(1);
    told[0].files.remove("src/main.rt");
    fs::remove_file(world.disk.path().join("lo-w/src/main.rt")).expect("a file");
    let (plan, asks) = world.plan(&told, &PROVE);
    let (said, _) = world.says(&plan, &asks, Action::Prove);
    assert_eq!(said, Verdict::Conditional(vec!["lo_w".to_owned()], None));

    assert!(told[0].is_foreign);
    told[0].is_foreign = false;
    let (plan, asks) = world.plan(&told, &PROVE);
    let (said, has_passed) = world.says(&plan, &asks, Action::Prove);
    assert!(has_passed);
    assert_eq!(said, Verdict::Wrong);
}

#[test]
#[ignore = "it needs the toolchain and the runner: rattle/test_runner.sh"]
fn a_hosted_program_stays_conditional_after_removing_the_last_extern() {
    let world = World::new(TWO);
    let (plan, asks) = world.plan(&world.crates(2), &Mode::HostedLinked { executable: None });
    let (said, passed) = world.says(&plan, &asks, Action::Prove);
    assert!(passed, "{said:?}");
    if crate::is_native() {
        assert_eq!(said, Verdict::Wrong);
    } else {
        assert_eq!(said, Verdict::Conditional(vec![], None));
    }
}

#[test]
#[ignore = "it needs the toolchain and the runner: rattle/test_runner.sh"]
fn only_the_hosted_entry_accepts_theorem_and_typing_without_an_image() {
    let world = World::new(TWO);
    fs::write(
        world.disk.path().join("top/src/main.rt"),
        "unsafe extern \"C\" { safe fn far() -> u8; }\nfn main() -> u8 { far() }\n",
    )
    .unwrap();
    let told = world.crates(2);
    let (plan, asks) = world.plan(&told, &Mode::HostedLinked { executable: None });
    let (said, passed) = world.says(&plan, &asks, Action::Prove);
    assert!(passed, "{said:?}");
    if crate::is_native() {
        assert_eq!(said, Verdict::Wrong);
        return;
    }
    assert_eq!(said, Verdict::Conditional(vec!["top".to_owned()], None));

    // The very same theorem bytes from a file do not establish that this plan proved them.
    let cut = world.cut(
        &plan,
        &asks,
        Action::Prove,
        |step| step.kind == Kind::Typing && step.crate_name == "top",
        "top.theorem",
    );
    let (said, passed) = world.says(&cut, &asks, Action::Prove);
    assert!(passed);
    assert_eq!(said, Verdict::Wrong);
}

#[test]
#[ignore = "it needs the toolchain and the runner: rattle/test_runner.sh"]
fn a_script_that_nobody_asked_for_is_refused() {
    let world = World::new(TWO);
    let (plan, _) = world.plan(&world.crates(1), &PROVE);
    let id = plan.aims().last().expect("a claim").needs[0];
    let mut step = plan.step(id).expect("a step").clone();
    step.kind = Kind::Image;
    step.command = vec!["rattle/snek_runner/image.sh".to_owned()];
    let plan = plan.replaced(id, step);
    let mut asks = Asks::default();
    let told = world.crates(1);
    asks.note(&plan, &told, &PROVE, None).expect("its crates");
    let session = Session::new(&plan, world.host.toolchain.clone(), Policy::Reuse, 1);
    let folders = BTreeMap::new();
    let done = world
        .host
        .drive(session, Action::Prove, &asks, &folders, |_| Ok(None));
    // It ends before any step starts, so it says nothing of a claim either.
    assert!(done.is_err());
}

/// The runner checks the library and the compiler for the step that it asks about, so no answer may start another one.
#[test]
#[ignore = "it needs the toolchain and the runner: rattle/test_runner.sh"]
fn files_that_nobody_asked_for_start_no_step() {
    let world = World::new(TWO);
    let (plan, asks) = world.plan(&world.crates(1), &PROVE);
    let toolchain = &world.host.toolchain;
    let session = Session::new(&plan, toolchain.clone(), Policy::Afresh, 1);
    let folders = BTreeMap::new();
    let runner = Runner {
        program: world.host.runner.as_ref().expect(NEEDS),
        action: Action::Prove,
        crates: world.host.crates(),
        store: &world.host.store,
        sandbox: &world.host.sandbox,
        folders: &folders,
    };
    let request = runner.request(&session, toolchain, &asks).expect("a plan");
    let mut child = runner.program.take().expect("the runner");
    let to = Mutex::new(child.child.stdin.take().expect("stdin"));
    let mut from = child.child.stdout.take().expect("stdout");
    send(&to, &request).expect("a request");
    let mut other = None;
    while let Ok((tag, mut it)) = receive(&mut from) {
        match tag {
            LOOK => {
                let mut out = Message::tagged(LOOK);
                out.number(it.number().expect("a step"));
                out.flag(false);
                out.text("");
                send(&to, &out).expect("an answer");
            }
            WANT => {
                let asked = it.number().expect("a step");
                assert!(other.is_none(), "the budget is for one step");
                // One that reads just files, so that nothing else keeps it from starting.
                let ready = |step: &Step| {
                    let mut inputs = step.inputs.values();
                    inputs.all(|it| matches!(it, snek::plan::From::File(_)))
                };
                let at = plan.steps().enumerate();
                let mut ready = at.filter(|(at, it)| *at != asked && ready(it.1));
                let (at, (_, step)) = ready.next().expect("another step");
                for it in step.inputs.values() {
                    if let snek::plan::From::File(it) = it {
                        world.host.store.file(*it).expect("a file");
                    }
                }
                other = Some(at);
                let mut out = Message::tagged(WANT);
                out.number(at);
                out.text("");
                out.text("");
                send(&to, &out).expect("an answer");
            }
            MADE | ENDED => panic!("it ran step {other:?}, which it never asked about"),
            _ => {}
        }
    }
    assert!(other.is_some(), "it asked for no step");
    assert!(!child.wait().expect("its end").success());
}

#[test]
#[ignore = "it needs the toolchain and the runner: rattle/test_runner.sh"]
fn a_trial_is_no_proof() {
    let world = World::new(TWO);
    let told = world.crates(2);
    let (plan, asks) = world.plan(&told, &Mode::Trial { only: Vec::new() });
    let (said, has_passed) = world.says(&plan, &asks, Action::Check);
    assert!(has_passed);
    assert_eq!(said, Verdict::Trial);
    let (said, has_passed) = world.says(&plan, &asks, Action::Prove);
    assert!(has_passed);
    assert_eq!(said, Verdict::Wrong);

    // The command of a proof with one more word is a trial, whatever the plan calls it.
    let (plan, asks) = world.plan(&told, &PROVE);
    let mut trials = 0;
    for id in plan.aims().last().expect("a claim").needs.clone() {
        let mut step = plan.step(id).expect("a step").clone();
        if step.kind != Kind::Theorem {
            continue;
        }
        step.command.push("--trial".to_owned());
        let (said, _) = world.says(&plan.replaced(id, step), &asks, Action::Prove);
        assert!(
            matches!(said, Verdict::Wrong | Verdict::Failed(..)),
            "{said:?}"
        );
        trials += 1;
    }
    assert!(trials > 0);
}

#[test]
#[ignore = "it needs the toolchain and the runner: rattle/test_runner.sh"]
fn confirmation_checks_the_saved_states_and_the_pin() {
    let mut world = World::new(TWO);
    let runner = world.host.runner.as_mut().expect(NEEDS);
    let mut toolchain = world.host.toolchain.clone();
    runner.confirm(&toolchain).expect("the pinned compiler");
    toolchain.compiler = Digest::of(b"a different compiler");
    assert!(runner.confirm(&toolchain).is_err());
    // Corrupt the last hint, leaving both the compiler and its expected hash alone.
    *runner.host.0.last_mut().unwrap() ^= 1;
    assert!(runner.confirm(&world.host.toolchain).is_err());
}

fn printing_plan(world: &World) -> (Plan, Asks) {
    let told = world.crates(2);
    let printing = snek::plan::Printing {
        wanted: snek::answers::Wanted {
            shown: vec!["top::main".to_owned()],
            exports: Vec::new(),
            interpreted: Vec::new(),
            calls: None,
        },
        cases: Some(BTreeMap::new()),
    };
    let (mut plan, mut asks) = (Plan::new(), Asks::default());
    let (logic, tools) = (&world.host.logic, &world.host.tools);
    plan.add(&told, &PROVE, logic, tools, Some(&printing))
        .expect("a plan");
    asks.note(&plan, &told, &PROVE, None).expect("its crates");
    (plan, asks)
}

#[test]
#[ignore = "it needs the toolchain and the runner: rattle/test_runner_regressions.sh"]
fn worker_marker_seals_the_real_executable() -> Result<()> {
    let world = World::new(TWO);
    let host = &world.host;
    let worker = host.store.scratch().join("worker");
    let image = fs::read(&worker)?;
    let expected = env!("SNEK_WORKER_DIGEST");
    assert_eq!(host.toolchain.worker.to_string(), expected);
    let prefix = ["SNEK_WORKER_", "DIGEST="].concat();
    let prefix = prefix.as_bytes();
    let offsets = image
        .windows(prefix.len())
        .enumerate()
        .filter_map(|(i, bytes)| (bytes == prefix).then_some(i + prefix.len()))
        .collect::<Vec<_>>();
    assert_eq!(
        offsets.len(),
        1,
        "the bundled runner must not match its own source"
    );
    assert_eq!(&image[offsets[0]..offsets[0] + 64], expected.as_bytes());

    // Rust replay checks the runner's actual lookup key. A confirmation alone
    // would check only the shared sandbox digest, which excludes the worker.
    let (plan, asks) = printing_plan(&world);
    let check = |toolchain| -> Result<()> {
        let session = Session::new(&plan, toolchain, Policy::OnlyLook, 1);
        let (session, _, verdicts) =
            host.drive(session, Action::Status, &asks, &BTreeMap::new(), |_| {
                Ok(None)
            })?;
        assert!(verdicts.is_some(), "{NEEDS}");
        assert!(
            plan.steps()
                .any(|(id, step)| step.kind == Kind::Build && session.resolved(id).is_some())
        );
        Ok(())
    };
    check(host.toolchain.clone())?;
    let mut wrong = host.toolchain.clone();
    wrong.worker = Digest::of(b"another worker");
    assert!(
        check(wrong)
            .unwrap_err()
            .to_string()
            .contains("the runner didn't do what snek would")
    );
    Ok(())
}

#[test]
#[ignore = "it needs the toolchain and the runner: rattle/test_runner_regressions.sh"]
fn refuses_damaged_worker_markers() -> Result<()> {
    let world = World::new(TWO);
    let host = &world.host;
    let runner = host.runner.as_ref().expect(NEEDS);
    runner.confirm(&host.toolchain)?;
    // Only this run's private copy changes. Keep the same, otherwise valid,
    // host message and compiler pin, including when putting the marker back.
    let worker = host.store.scratch().join("worker");
    let prefix = ["SNEK_WORKER_", "DIGEST="].concat();
    let good = format!("{prefix}{}", host.toolchain.worker);
    let other = format!("{prefix}{}", Digest::of(b"another worker"));
    for (image, diagnostic) in [
        (String::from("no marker"), "missing worker digest marker"),
        (
            format!("{prefix}{}", "a".repeat(63)),
            "truncated worker digest marker",
        ),
        (
            format!("{good}{prefix}{}", "F".repeat(64)),
            "malformed worker digest marker",
        ),
        (
            format!("{good}{other}"),
            "conflicting worker digest markers",
        ),
    ] {
        fs::write(&worker, image)?;
        let mut child = Command::new(&runner.path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        super::write(child.stdin.as_mut().unwrap(), &runner.host)?;
        let output = child.wait_with_output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{stderr}");
        assert!(
            stderr.contains(diagnostic),
            "wanted {diagnostic}, got {stderr}"
        );
        fs::write(&worker, &good)?;
        runner.confirm(&host.toolchain)?;
    }
    fs::write(worker, good.repeat(2))?;
    runner.confirm(&host.toolchain)
}

/// The answers and the report of a test are only worth what made the program that gave them.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
#[ignore = "it needs the toolchain and the runner: rattle/test_runner.sh"]
fn what_ran_has_to_come_from_a_verdict() {
    // `top` returns what this does, and nothing prints a program that ends badly.
    let world = World::new("pub fn two() -> u8 { 0 }\n\n#[test]\nfn is_two() { let _ = two(); }\n");
    let (plan, asks) = printing_plan(&world);
    let (said, has_passed) = world.says(&plan, &asks, Action::Prove);
    assert!(has_passed);
    assert_eq!(said, Verdict::Answered);
    let cut = world.cut(
        &plan,
        &asks,
        Action::Prove,
        |it| it.kind == Kind::Print,
        "top.mir",
    );
    let (said, has_passed) = world.says(&cut, &asks, Action::Prove);
    assert!(has_passed);
    assert_eq!(said, Verdict::Wrong);

    let told = world.crates(1);
    let (plan, asks) = world.plan(&told, &Mode::Tests);
    let (said, has_passed) = world.says(&plan, &asks, Action::Tests);
    assert!(has_passed);
    assert!(matches!(said, Verdict::Tested(_)), "{said:?}");
    let Claim::Tested { .. } = &plan.aims().last().expect("a claim").claim else {
        panic!("no test")
    };
    let test = plan.steps().find(|it| it.1.kind == Kind::Test);
    let program = test.expect("a test").1.command[1].clone();
    let list = test.expect("a test").1.command[2].clone();
    // The test runs something else, or another list, or its program was proved on another library.
    let is_harness = |kind: Kind, end: &'static str| {
        move |it: &Step| it.kind == kind && it.outputs.iter().any(|it| it.ends_with(end))
    };
    let is_test = |it: &Step| it.kind == Kind::Test;
    let verdict = |it: &Step| {
        it.kind == Kind::Verdict && it.inputs.contains_key("proofs/lo_w_harness.theorem")
    };
    type Is<'a> = &'a dyn Fn(&Step) -> bool;
    let cuts: [(Is<'_>, &str); 7] = [
        (&is_test, &program),
        (&is_test, &list),
        (&is_harness(Kind::Interface, "_harness.rti"), "-tests.rti"),
        (&is_harness(Kind::Bodies, "_harness.rtb"), "-tests.rti"),
        (
            &is_harness(Kind::Theorem, "_harness.theorem"),
            "-tests.contracts",
        ),
        (&verdict, "-tests.rtb"),
        (&verdict, "-tests.typing"),
    ];
    for (is_it, end) in cuts {
        let cut = world.cut(&plan, &asks, Action::Tests, is_it, end);
        let (said, has_passed) = world.says(&cut, &asks, Action::Tests);
        assert!(has_passed, "{end}");
        assert_eq!(said, Verdict::Wrong, "{end}");
    }
}

#[test]
#[ignore = "it needs the toolchain and the runner: rattle/test_runner.sh"]
fn a_pass_with_another_bundle_of_the_same_library_counts_for_nothing() {
    #[cfg(target_os = "macos")]
    crate::checked::open_own().expect("the executable hash normally set by main");
    let mut world = World::new(TWO);
    let before = crate::checked::Tree::of(&world.host).expect("its files");
    assert_eq!(
        crate::checked::Tree::of(&world.host).expect("them again"),
        before
    );
    let pinned = world.host.toolchain.clone();
    world.host.toolchain.stdlib = "0".repeat(64);
    assert_ne!(
        crate::checked::Tree::of(&world.host).expect("another library"),
        before
    );
    world.host.toolchain = pinned;
    for name in [
        "MIR2LLVM_HOSTED_ALLOCATOR",
        "MIR2LLVM_HOSTED_CGUS",
        "MIR2LLVM_HOSTED_FEATURES",
    ] {
        let with = crate::checked::Tree::with(&world.host, |it| (it == name).then(|| "2".into()));
        assert_ne!(with.expect("other hosted code"), before, "{name}");
    }
    world.host.toolchain.compiler = Digest::of(b"a different compiler");
    assert_ne!(
        crate::checked::Tree::of(&world.host).expect("another compiler"),
        before
    );
}

/// As when a signal ends the runner, and not what an image's script started in the background.
#[cfg(unix)]
#[test]
fn what_a_runner_left_ends_with_it() {
    use std::io::{BufRead, BufReader};
    let mut command = Command::new("sh");
    command
        .args(["-c", "trap '' INT; sleep 60 & echo $!"])
        .stdout(Stdio::piped());
    let (child, group) = crate::sandbox::process::spawn(&mut command).expect("a shell");
    let mut started = Started { child, group };
    let mut line = String::new();
    let mut out = BufReader::new(started.child.stdout.take().expect("its output"));
    out.read_line(&mut line).expect("a PID");
    let left: i32 = line.trim().parse().expect("a PID");
    let mut info = std::mem::MaybeUninit::<libc::siginfo_t>::uninit();
    // SAFETY: info is writable. WNOWAIT leaves the exited shell for its owner to reap.
    let ended = unsafe {
        let options = libc::WEXITED | libc::WNOWAIT;
        libc::waitid(libc::P_PID, started.child.id(), info.as_mut_ptr(), options)
    };
    assert_eq!(ended, 0);
    drop(started);
    let start = std::time::Instant::now();
    while crate::unix::kill_process(left, crate::unix::Signal::ZERO).is_ok() {
        assert!(start.elapsed().as_secs() < 20, "it still runs");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[cfg(target_arch = "aarch64")]
#[test]
#[ignore = "requires the installed hosted runner and LLVM"]
fn a_failed_printing_helper_retires_prior_exports() -> Result<()> {
    let mut world = World::new(TWO);
    let host = &mut world.host;
    host.runner
        .as_mut()
        .expect(NEEDS)
        .printers
        .remove("mirtext");
    host.tools.hosted_helpers.remove("mirtext");
    let invalid = host.store.add_bytes(b"invalid package")?;
    host.tools.hosted_packages.insert("mirtext".into(), invalid);
    let out = tempfile::tempdir()?;
    host.out = Some(out.path().to_owned());
    for name in ["spike", "spike.mir"] {
        fs::write(out.path().join(name), b"old")?;
    }
    let result = host.run_group(
        &[&host.chain("spike")?],
        &PROVE,
        Policy::Reuse,
        crate::Answers::Check,
        crate::O3Options::default(),
        crate::Group::Hosted(None),
    );
    let Err(error) = result else {
        panic!("the invalid helper package succeeded")
    };
    assert!(format!("{error:#}").contains("mirtext"), "{error:#}");
    assert_eq!(fs::read_dir(out.path())?.count(), 0);
    Ok(())
}

#[cfg(target_arch = "aarch64")]
#[test]
#[ignore = "requires the installed hosted runner and LLVM"]
fn a_stale_helper_cannot_hide_a_failing_library() -> Result<()> {
    let mut world = World::new("pub fn two() -> u8 ensures { result ≡ 3 } { 2 }\n");
    world
        .host
        .runner
        .as_mut()
        .expect(NEEDS)
        .printers
        .remove("mirtext");
    let tools = &mut world.host.tools;
    tools.hosted_helpers.remove("mirtext");
    tools
        .stale_helpers
        .insert("mirtext".into(), Digest::of(b"stale"));
    let tools = world.host.printing_tools(Policy::Reuse)?;
    assert!(tools.hosted_helpers.contains_key("mirtext"));

    // A printable program and an independent library with a false contract.
    fs::remove_file(world.disk.path().join("lo-w/src/main.rt"))?;
    fs::write(
        world.disk.path().join("top/src/main.rt"),
        "fn main() -> u8 { 0 }\n",
    )?;
    let mut crates = world.crates(2);
    crates[1].below.clear();
    let mut plan = Plan::new().for_hosted(true);
    let mut asks = Asks::default();
    let print = snek::plan::Printing {
        wanted: Default::default(),
        cases: None,
    };
    for (chain, printing) in [(&crates[1..], Some(&print)), (&crates[..1], None)] {
        plan.add(chain, &PROVE, &world.host.logic, &tools, printing)?;
        asks.note(&plan, chain, &PROVE, None)?;
    }
    assert!(!plan.needs_hosted_driver());
    let (said, passed) = world.says(&plan, &asks, Action::Prove);
    assert!(!passed && matches!(said, Verdict::Failed(..)), "{said:?}");
    Ok(())
}
