use super::*;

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
    assert!(rust.contains(&"spike".to_owned()) && !rust.contains(&own));
    assert!(rust.iter().all(|it| all.contains(it)) && all.contains(&own));
    let words = [own];
    assert_eq!(kept(&manifest, &words).unwrap(), words);
    let error = programs(&manifest, &words).unwrap_err().to_string();
    assert!(error.ends_with("whose snek.toml has no [rs]"), "{error}");
}

#[test]
fn a_hosted_proof_without_a_verdict_records_the_program_and_retires_its_outputs() -> Result<()> {
    let krate = |name: &str, root: &str, below: Vec<String>| Crate {
        folder: format!("rattle/{name}"),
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
    for name in ["helper", "snek_runner", "snek_runner.mir"] {
        fs::write(out.path().join(name), b"old")?;
    }
    let older = take_outputs(&plan, out.path())?;
    assert!(!out.path().join("snek_runner").exists());
    assert!(!out.path().join("snek_runner.mir").exists());
    drop(older);
    assert_eq!(fs::read(out.path().join("helper"))?, b"old");
    assert_eq!(fs::read_dir(out.path())?.count(), 1);
    Ok(())
}

/// The image that a verdict is about can't be made there, and whoever names the crate has to hear that as well.
#[cfg(feature = "llvm")]
#[test]
fn a_hosted_proof_of_named_foreign_code_says_what_it_leaves_unchecked() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let (root, caches) = (folder.path().join("repo"), folder.path().join("caches"));
    for (path, text) in [
        (
            "snek.toml",
            r#"
targets = ["host"]
repository = "o/r"
upstream = {}
[rattle]
commit = "0000000000000000000000000000000000000000"
hosts = {}
"#,
        ),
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
    ] {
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
        mir_url: None,
        stdlib: caches.join("stdlib"),
        checkout: caches.join("src"),
        shell: String::new(),
    };
    fs::create_dir_all(&pins.stdlib)?;
    fs::create_dir_all(&pins.checkout)?;
    let store = Store::open(&caches.join("snek"), SystemTime::now())?;
    let sandbox = Sandbox::new(&caches, &pins, &store)?;
    let mut host = Host {
        manifest: repo.manifest()?,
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
        hosted: Some(hosted_llvm::Builder::of_arm64(caches.join("hosted"))),
        hosted_requested: false,
    };
    let mode = Mode::Prove { executable: None };
    let noted = |chains: &[Chain]| -> Result<Vec<String>> {
        // No step can run, as what a run says of its crates doesn't need one.
        let (outcome, _) = host.run(chains, &mode, Policy::OnlyLook, Answers::Skip)?;
        let notes = outcome.notes.into_iter();
        Ok(notes
            .filter(|it| it.text.starts_with("its axioms aren't checked here"))
            .map(|it| it.step)
            .collect())
    };
    let named = |name: &str| {
        host.crates()
            .chains(&[name.to_owned()], Folders::Each)
            .and_then(|it| noted(&it))
    };
    assert_eq!(named("calls")?, ["calls"]);
    assert!(named("plain")?.is_empty());
    // A run of all says it once.
    let (all, left_out) = host.without_images(host.all()?)?;
    assert!(left_out.is_empty());
    assert_eq!(noted(&all)?, ["calls"]);

    // On native Linux the same override cannot turn a linked verdict into a
    // conditional proof without the axiom comparison.
    host.tools.native_x64 = true;
    let calls = host.chain("calls")?;
    assert!(!host.hosted_chain(&calls));
    host.hosted_requested = true;
    let (linked, _) = host.proving(&calls, None, Reader::Run(&host.store))?;
    assert!(matches!(linked, Mode::Linked(_)));
    let request = Mode::Prove {
        executable: Some(Level::Default),
    };
    let result = host.run(&[calls], &request, Policy::OnlyLook, Answers::Skip);
    assert!(result.err().unwrap().to_string().contains("[foreign]"));
    Ok(())
}
