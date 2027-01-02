use super::*;

#[test]
fn raw_output_keeps_success_notes() {
    let outcome = Outcome {
        ok: true,
        runner_warning: None,
        foreign_image_unchecked: false,
        dependencies: checked::Dependencies::default(),
        is_narrow: false,
        ran: Vec::new(),
        reused: 0,
        crates: Vec::new(),
        failures: Vec::new(),
        notes: vec![Note {
            step: "b.executable".to_owned(),
            text: "declined b::hot\n".to_owned(),
        }],
        wrote: Vec::new(),
        deleted: Vec::new(),
        differs: Vec::new(),
        outdated: BTreeSet::new(),
    };
    assert_eq!(raw_text(&outcome), "declined b::hot\n");
}

#[test]
fn o3_diagnostics_conflict_with_foreign_modes() {
    for words in [
        "snek prove --o3 --notes --foreign a",
        "snek prove --o3 --no-fallback --foreign a",
        "snek prove --o3 --notes --image image a",
        "snek prove --o3 --no-fallback --image image a",
    ] {
        assert!(Cli::try_parse_from(words.split(' ')).is_err(), "{words}");
    }
}

fn parse(words: &str) -> Cli {
    Cli::try_parse_from(words.split(' ')).unwrap()
}

#[test]
fn prove_and_bench_accept_hosted_as_an_explicit_backend() {
    assert!(matches!(
        parse("snek prove --executable spike").command,
        Task::Prove { hosted: false, .. }
    ));
    for mode in [
        "--executable",
        "--o3",
        "--unproved",
        "--tests",
        "--check",
        "--write",
    ] {
        let cli = parse(&format!("snek prove --hosted {mode} spike"));
        assert!(matches!(cli.command, Task::Prove { hosted: true, .. }));
    }
    for args in ["spike", "--foreign spike", "--image image spike"] {
        assert!(Cli::try_parse_from(format!("snek prove --hosted {args}").split(' ')).is_err());
    }
    #[cfg(feature = "rs")]
    assert!(matches!(parse("snek bench --hosted spike").command, Task::Bench(it) if it.hosted));
}

#[test]
fn a_stale_only_run_names_no_crate() {
    for words in [
        "snek prove --write --stale",
        "snek prove --write --stale --upload",
        "snek prove --write --stale --json",
    ] {
        let command = parse(words).command;
        assert!(
            matches!(command, Task::Prove { stale: true, .. }),
            "{words}"
        );
    }
    assert!(matches!(
        parse("snek list --stale").command,
        Task::List { stale: true, .. }
    ));
    for words in [
        "snek prove --stale",
        "snek prove --check --stale",
        "snek prove --o3 --stale",
        "snek prove --image image --stale",
        "snek prove --affected",
        "snek prove --check --affected",
        "snek prove --check --affected a",
        "snek prove --executable --affected a",
        "snek prove --write --stale a",
        "snek prove --write --stale --affected",
        "snek prove --write --stale --bootstrap-cases",
        "snek list --stale a",
    ] {
        assert!(Cli::try_parse_from(words.split(' ')).is_err(), "{words}");
    }
}

#[test]
fn a_trial_takes_more_than_one_prefix() {
    for (words, expected) in [
        ("snek check a", &[][..]),
        ("snek check a --only f", &["f"]),
        ("snek check --only f a --only g-h", &["f", "g-h"]),
        ("snek check a --only f,g-h --only i", &["f", "g-h", "i"]),
    ] {
        let Task::Check { chosen, only, .. } = parse(words).command else {
            panic!("{words}")
        };
        assert_eq!(
            (chosen.crates, only),
            (
                vec!["a".to_owned()],
                expected.iter().map(|it| (*it).to_owned()).collect()
            )
        );
    }
}

/// Every name starts with an empty prefix, so it would try the whole crate.
#[test]
fn a_trial_takes_no_empty_prefix() {
    for words in ["snek check a --only f,", "snek check a --only f,,g"] {
        assert!(Cli::try_parse_from(words.split(' ')).is_err(), "{words}");
    }
}

#[test]
fn any_command_can_limit_the_cache() {
    for words in [
        "snek --cache-days 2 --cache-gb 3 cache prune",
        "snek prove a --cache-days 2 --cache-gb 3",
    ] {
        let limits = parse(words).keep.limits();
        assert_eq!(limits.age, Duration::from_secs(2 * 86400));
        assert_eq!(limits.size, 3_000_000_000);
    }
    for words in [
        "snek cache",
        "snek --cache-days soon status",
        "snek --cache-gb -1 status",
    ] {
        assert!(Cli::try_parse_from(words.split(' ')).is_err(), "{words}");
    }
}

/// `just bench` runs what Rust is made of, and `just mir` also keeps the MIR of what LLVM makes a library of.
#[test]
fn a_library_for_c_is_kept_and_not_run() {
    let manifest = Repo::find().unwrap().manifest().unwrap();
    let own = "c_abi_models".to_owned();
    let rust = programs(&manifest, &[]).unwrap();
    let all = kept(&manifest, &[]).unwrap();
    assert!(
        rust.contains(&"rattle/spike".to_owned())
            && !rust.contains(&"rattle/c_abi_models".to_owned())
    );
    assert!(
        rust.iter().all(|it| all.contains(it)) && all.contains(&"rattle/c_abi_models".to_owned())
    );
    let words = [own];
    assert_eq!(kept(&manifest, &words).unwrap(), ["rattle/c_abi_models"]);
    let error = programs(&manifest, &words).unwrap_err().to_string();
    assert!(error.ends_with("whose snek.toml has no [rs]"), "{error}");
}

#[test]
fn a_hosted_proof_without_a_verdict_records_the_program_and_retires_its_outputs() -> Result<()> {
    let krate = |name: &str, root: &str, below: Vec<String>| Crate {
        folder: format!("rattle/{name}"),
        name: name.to_owned(),
        files: [(root.to_owned(), snek::Digest::of(b"source"))].into(),
        below,
        is_foreign: true,
        of_program: BTreeSet::new(),
    };
    let library = krate("helper", "src/lib.rt", vec![]);
    let runner = krate("snek_runner", "src/main.rt", vec!["helper".into()]);
    let mut plan = Plan::new().for_hosted(true);
    plan.add(
        &[library, runner],
        &Mode::HostedLinked { executable: None },
        &Logic::default(),
        &Tools::default(),
        None,
    )?;
    assert!(plan.exports().is_empty());
    let programs: Vec<_> = plan
        .aims()
        .iter()
        .map(|aim| proof_program(&plan, aim))
        .collect();
    assert_eq!(programs, [None, Some("snek_runner")]);
    let out = tempfile::tempdir()?;
    for name in [
        "helper",
        "snek_runner",
        "snek_runner.mir",
        "snek_runner.axioms",
        "snek_runner-unproved",
        "snek_runner-unproved.axioms",
    ] {
        fs::write(out.path().join(name), b"old")?;
    }
    let older = take_outputs(&plan, out.path(), &Group::Hosted(None))?;
    assert!(!out.path().join("snek_runner").exists());
    assert!(!out.path().join("snek_runner.mir").exists());
    assert!(!out.path().join("snek_runner.axioms").exists());
    assert!(!out.path().join("snek_runner-unproved").exists());
    assert!(!out.path().join("snek_runner-unproved.axioms").exists());
    drop(older);
    assert_eq!(fs::read(out.path().join("helper"))?, b"old");
    assert_eq!(fs::read_dir(out.path())?.count(), 1);
    Ok(())
}

/// A host that can only look, for a repository with these files beside its `snek.toml`.
#[cfg(feature = "llvm")]
fn host_of(folder: &Path, more: &[(&str, &str)]) -> Result<Host> {
    let (root, caches) = (folder.join("repo"), folder.join("caches"));
    let own = (
        "snek.toml",
        r#"
targets = ["host"]
repository = "o/r"
upstream = {}
[rattle]
commit = "0000000000000000000000000000000000000000"
hosts = {}
"#,
    );
    for (path, text) in more.iter().copied().chain([own]) {
        let path = root.join(path);
        fs::create_dir_all(path.parent().context("it is in a folder")?)?;
        fs::write(path, text)?;
    }
    let made = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(&root)
        .status()?;
    assert!(made.success());
    let repo = Repo::at(root)?;
    let pins = repo::Pins {
        commit: "0".repeat(40),
        compiler: snek::Digest::of(b"compiler"),
        stdlib_hash: "0".repeat(64),
        manifest: Some(snek::Digest::of(b"")),
        stdlib_url: None,
        stdlib: caches.join("stdlib"),
        checkout: caches.join("src"),
        shell: String::new(),
    };
    fs::create_dir_all(&pins.stdlib)?;
    fs::create_dir_all(&pins.checkout)?;
    let store = Store::open(&caches.join("snek"), SystemTime::now())?;
    let sandbox = Sandbox::new(&caches, &pins, &store)?;
    let manifest = repo.manifest()?;
    let tools = tools_bundle::ToolsBundle::of(Some(manifest.root()), caches.join("snek"));
    Ok(Host {
        manifest,
        externals: Externals::default(),
        mirs: Mirs::new(&caches.join("snek"), mir::Kind::Mir),
        lines: Mirs::new(&caches.join("snek"), mir::Kind::Lines),
        logic: Logic::default(),
        tools: Tools::default(),
        out: None,
        seen: repo.seen(),
        repo,
        store,
        runner: None,
        toolchain: Toolchain {
            compiler: pins.compiler,
            stdlib: pins.stdlib_hash.clone(),
            checkout: pins.commit.clone(),
            worker: sandbox.worker_digest(),
            image_tools: sandbox.image_tools_digest(),
            sandbox: sandbox.digest(),
        },
        budget: drive::BUDGET,
        sandbox,
        library: Library::new(pins),
        hosted: Some(hosted_llvm::Builder::of_arm64(caches.join("hosted"), tools)),
        hosted_requested: false,
    })
}

/// The image that a verdict is about can't be made there, and whoever names the crate has to hear that as well.
#[cfg(feature = "llvm")]
#[test]
fn a_hosted_proof_of_named_foreign_code_says_what_it_leaves_unchecked() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let mut host = host_of(
        folder.path(),
        &[
            ("rattle/plain/snek.toml", ""),
            ("rattle/plain/src/main.rt", "fn main() {}"),
            (
                "rattle/calls/snek.toml",
                r#"
[foreign]
image = "image.sh"
sources = ["native.c"]
axioms = "calls.axioms"
stack = 4096
"#,
            ),
            ("rattle/calls/src/main.rt", "fn main() {}"),
            ("rattle/calls/calls.axioms", ""),
            ("image.sh", ""),
            ("native.c", ""),
        ],
    )?;
    let mode = Mode::Prove { executable: None };
    let run = |chains: &[Chain]| {
        // No step can run, as what a run says of its crates doesn't need one.
        host.run(
            chains,
            &mode,
            Policy::OnlyLook,
            Answers::Skip,
            O3Options::default(),
        )
    };
    let noted = |chains: &[Chain]| -> Result<Vec<String>> {
        let (outcome, folders) = run(chains)?;
        let shown: serde_json::Value = serde_json::from_str(&json(&outcome)?)?;
        let is_partial = shown["foreign_image_unchecked"] == true;
        let warns = outcome.text(&folders).contains("WARNING: [foreign] images");
        assert_eq!(is_partial, warns);
        let notes = outcome.notes.into_iter();
        let steps: Vec<_> = notes
            .filter(|it| {
                it.text
                    .starts_with("its native image axioms require a verdict")
            })
            .map(|it| it.step)
            .collect();
        assert_eq!(is_partial, !steps.is_empty());
        Ok(steps)
    };
    let named = |name: &str| {
        host.crates()
            .chains(&[name.to_owned()], Folders::Each)
            .and_then(|it| noted(&it))
    };
    assert_eq!(named("calls")?, ["calls"]);
    assert!(named("plain")?.is_empty());
    // A run of all says it once.
    let all = host.all()?;
    assert_eq!(noted(&all)?, ["calls"]);

    // Only a real declaration needs an image, and a run of all may not leave such a program out.
    let main = host.repo.root.join("rattle/plain/src/main.rt");
    fs::write(&main, "// no extern \"C\"\nfn is_extern() {}\nfn main() {}")?;
    assert_eq!(noted(&all)?, ["calls"]);
    fs::write(&main, "unsafe extern \"C\" { fn far(); }\nfn main() {}")?;
    let refused = run(&all).err().context("it was left out")?;
    assert!(refused.is::<Undeclared>(), "{refused}");
    let refused = refused.to_string();
    assert!(
        refused.contains("plain calls foreign code in rattle/plain/src/main.rt"),
        "{refused}"
    );

    // On native Linux the same override cannot turn a linked verdict into a
    // conditional proof without the axiom comparison.
    host.tools.native_x64 = true;
    let calls = host.chain("calls")?;
    assert!(!host.hosted_chain(&calls));
    host.hosted_requested = true;
    let linked = host.mode_for(&calls, &mode, false, Reader::Run(&host.store))?;
    assert!(matches!(linked, Mode::Linked(_)));
    let request = Mode::Prove {
        executable: Some(Level::Default),
    };
    let result = host.run(
        &[calls],
        &request,
        Policy::OnlyLook,
        Answers::Skip,
        O3Options::default(),
    );
    assert!(result.err().unwrap().to_string().contains("[foreign]"));
    Ok(())
}

/// Plain `snek prove` compares what a translation takes as given with the package that it prints, as `--write` and `--check` do.
#[cfg(feature = "llvm")]
#[test]
fn contracts_that_no_file_has_are_refused() -> Result<()> {
    let c = "[c]\nexports = { \"c::f\" = \"f\" }\nimports = { \"raw::g\" = \"g\" }";
    let rs =
        "deps = [\"model\"]\n[rs]\nexports = [\"r::f\"]\nstand-ins = { model = \"ours::model\" }";
    let folder = tempfile::tempdir()?;
    let host = host_of(
        folder.path(),
        &[
            ("rattle/model/snek.toml", "model-only = true"),
            ("rattle/plain/snek.toml", "[rs]\nexports = [\"plain::f\"]"),
            ("rattle/c/snek.toml", c),
            ("rattle/r/snek.toml", rs),
            (
                "rattle/reaches/snek.toml",
                "deps = [\"model\"]\n[rs]\nexports = [\"reaches::f\"]",
            ),
            (
                "rattle/web/snek.toml",
                "deps = [\"model\"]\n[js]\nexports = { \"web::f\" = \"f\" }",
            ),
        ],
    )?;
    assert!(!host.has_contracts("plain"));
    let package = |name: &str, called: &str, more: &str| {
        let interface = format!("public_fn {name}::f {{\nresult \"u32\"\n}}\n{more}");
        let mir = format!(
            "fn {name}::f() -> u32 {{ let _0: u32 _0 = call {called}() return _0 }}
            fn {called}() -> u32 {{ return 0:u32 }}"
        );
        rattle_fixtures::package(name, &interface, &mir).map_err(|it| anyhow::anyhow!(it))
    };
    let refused = |name: &str, package: Package, why: &str| {
        assert!(host.has_contracts(name), "{name}");
        let error = host.check_contracts(name, package).expect_err(why);
        assert!(error.to_string().contains(why), "{error}");
        error.to_string()
    };
    let imports = "public_import raw::g {\nresult \"u32\"\nsource fn g() -> u32;\n}\n";
    let own = || package("c", "\"raw::extern-g\"", imports);
    let error = refused(
        "c",
        own()?,
        "imports.axioms: the proof takes other contracts",
    );
    // With what belongs there and a reason, it passes.
    let (_, text) = error.split_once("These are all:\n").context("the axioms")?;
    let text = text.replace("`g`\n", "`g`\n    // Why: it is a test.\n");
    let file = host.repo.folder("c").join("imports.axioms");
    fs::write(&file, text)?;
    host.check_contracts("c", own()?)?;
    fs::write(&file, "")?;
    refused(
        "c",
        own()?,
        "imports.axioms: the proof takes other contracts",
    );

    let declared = "declared model::g {\nsource pub fn g() -> u32\n}\n";
    let why = "stand-ins.axioms: the proof takes other contracts";
    refused("r", package("r", "model::g", declared)?, why);
    for name in ["reaches", "web"] {
        refused(
            name,
            package(name, "model::g", declared)?,
            "`model` is `model-only`",
        );
    }
    Ok(())
}

#[test]
fn an_unproven_runner_shares_no_receipts_and_publishes_nothing() {
    let cache = Path::new("cache");
    let rust = Selection {
        unsafe_rust_runner: true,
        runner: None,
    };
    let named = Selection {
        unsafe_rust_runner: false,
        runner: Some("runner".into()),
    };
    let root = |it: &Selection, publish| it.root(cache, publish).ok();
    let own = |name: &str| Some(cache.join(name));
    assert_eq!(root(&rust, false), own("unsafe-rust-runner"));
    assert_eq!(root(&rust, true), None);
    assert!(rust.unverified().is_some());
    assert_eq!(root(&named, false), own("custom-runner"));
    // setup::find compares its digest with that of the installed runner.
    assert_eq!(root(&named, true), Some(cache.to_owned()));
    assert_eq!(root(&Selection::default(), false), Some(cache.to_owned()));
}

/// The runner decides what is proven on x86-64, so the hosted steps that follow take only its proofs.
#[test]
fn hosted_steps_rest_on_the_runners_proofs_alone() -> Result<()> {
    use snek::session::{Ended, Found, Order};
    let file = |text: &str| snek::Digest::of(text.as_bytes());
    let one = Crate {
        folder: "rattle/one".to_owned(),
        name: "one".to_owned(),
        files: [("src/main.rt".to_owned(), file("main"))].into(),
        below: Vec::new(),
        is_foreign: false,
        of_program: BTreeSet::new(),
    };
    let mut plan = Plan::new();
    let mode = Mode::Prove { executable: None };
    plan.add(&[one], &mode, &Logic::default(), &Tools::default(), None)?;
    let toolchain = || Toolchain {
        compiler: file("compiler"),
        stdlib: String::new(),
        checkout: String::new(),
        worker: file("worker"),
        image_tools: file("tools"),
        sandbox: file("sandbox"),
    };
    // The cache has what each step made, but for this one, which then runs.
    let run = |missing: Option<StepId>| {
        let mut session = Session::new(&plan, toolchain(), Policy::Reuse, 1);
        while let Some(order) = session.next() {
            let made = |id| {
                let outputs = plan.step(id).map(|it| it.outputs.clone());
                let outputs = outputs.into_iter().flatten();
                outputs.map(|it| (it.clone(), file(&it))).collect()
            };
            match order {
                Order::Look(id, _) if missing == Some(id) => session.found(id, Found::Nothing),
                Order::Look(id, _) => session.found(id, Found::Whole(made(id))),
                Order::Run(id, _) => session.ended(id, Ended::Passed(made(id))),
                _ => break,
            }
        }
        session
    };
    let keys = proof_keys(&run(None));
    assert!(!keys.is_empty());
    only_reuses(&run(None), &keys)?;
    let proofs = plan.steps().filter(|it| it.1.kind.proof().is_some());
    for (id, step) in proofs {
        // One that the Rust ran.
        assert!(
            only_reuses(&run(Some(id)), &keys).is_err(),
            "{}",
            step.name()
        );
        // One that some other run made.
        let key = run(None).resolved(id).context("a key")?.key;
        let mut others = keys.clone();
        assert!(others.remove(&key));
        assert!(only_reuses(&run(None), &others).is_err(), "{}", step.name());
    }
    Ok(())
}

#[cfg(feature = "llvm")]
#[test]
fn hosted_inputs_do_not_select_a_backend_or_run_during_native_planning() -> Result<()> {
    let fixture = include_str!("../tests/hosted-foreign/snek.toml");
    for opt_in in [false, true] {
        let root = tempfile::tempdir()?;
        let manifest = format!("hosted = {opt_in}\n{fixture}");
        let mut host = host_of(
            root.path(),
            &[
                ("rattle/fixture/snek.toml", &manifest),
                ("rattle/fixture/src/main.rt", "fn main() {}"),
                ("rattle/fixture/image.sh", ""),
                ("rattle/fixture/native.c", ""),
                ("rattle/fixture/native.axioms", ""),
            ],
        )?;
        let chain = host.chain("fixture")?;
        for native in [false, true] {
            host.tools.native_x64 = native;
            for requested in [false, true] {
                host.hosted_requested = requested;
                let resolve = |request: Mode| {
                    let hosted = host.use_hosted(&chain, &request, Answers::Skip);
                    host.mode_for(&chain, &request, hosted, Reader::Run(&host.store))
                };
                let proof = resolve(Mode::Prove { executable: None })?;
                assert_eq!(matches!(proof, Mode::Linked(_)), native);
                assert_eq!(
                    matches!(proof, Mode::HostedLinked { executable: None }),
                    !native
                );
                let build = !native || requested || opt_in;
                for level in [Level::Default, Level::O3] {
                    let mode = resolve(Mode::Prove {
                        executable: Some(level),
                    })?;
                    if build {
                        assert_eq!(
                            mode,
                            Mode::HostedLinked {
                                executable: Some(HostedExecutable {
                                    entry: "main".into(),
                                    level
                                })
                            }
                        );
                    } else {
                        assert!(matches!(mode, Mode::Linked(_)));
                    }
                }
                assert_eq!(
                    resolve(Mode::Unproved)?,
                    if build {
                        Mode::HostedUnproved(HostedExecutable {
                            entry: "main".into(),
                            level: Level::Default,
                        })
                    } else {
                        Mode::Unproved
                    }
                );
                assert_eq!(resolve(Mode::Foreign)?, Mode::Foreign);
            }
        }
    }
    Ok(())
}
