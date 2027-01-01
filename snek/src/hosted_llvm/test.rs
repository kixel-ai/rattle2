use super::*;
#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(any(target_os = "linux", target_os = "macos"), target_arch = "aarch64")
))]
use std::process::Command;

const FIXTURE: &[u8] = br#"{"hosted_version":1,"program":[{"function":{"body":[{"return":["u8","0"]}],"entry":null,"generics":{"parameters":0,"terms":[]},"hint":[],"name":"fixture::main","parameters":[],"result":"u8","variables":[]}}],"shims":[]}"#;

#[test]
fn a_proven_build_needs_the_mir_of_its_proof() {
    let check = |joined: Option<&str>, verdict: Option<&str>, is_proven| {
        let [joined, verdict] = [joined, verdict].map(|it| it.map(str::as_bytes));
        check_proven("a::main", joined, verdict, is_proven).map_err(|it| it.to_string())
    };
    assert!(check(Some("same"), Some("same"), true).unwrap().is_some());
    // A proof that nobody asked for gives LLVM no facts.
    assert!(check(Some("same"), Some("same"), false).unwrap().is_none());
    assert!(check(None, None, false).unwrap().is_none());
    for is_proven in [true, false] {
        let error = check(Some("other"), Some("same"), is_proven).unwrap_err();
        assert!(error.contains("isn't the one that was proven"), "{error}");
    }
    for (joined, verdict) in [(None, None), (Some("same"), None), (None, Some("same"))] {
        let error = check(joined, verdict, true).unwrap_err();
        assert!(error.contains("lacks the MIR"), "{error}");
    }
}

#[test]
fn hosted_selection_keeps_x86_native_default() {
    assert_eq!(use_hosted(), !crate::is_native());
    match NativeTarget::host() {
        Some(NativeTarget::LinuxX64) => {
            assert!(crate::is_native());
            assert_eq!(host_target().unwrap(), NativeTarget::LinuxX64);
        }
        Some(target @ (NativeTarget::LinuxArm64 | NativeTarget::MacArm64)) => {
            assert!(!crate::is_native());
            assert_eq!(host_target().unwrap(), target);
        }
        _ => assert!(host_target().is_err()),
    }
}

#[test]
fn only_thinlto_needs_the_targets_linker() {
    for (target, linker) in [
        (NativeTarget::LinuxArm64, "ld.lld"),
        (NativeTarget::MacArm64, "llvm-lto2"),
    ] {
        let without = needs(target, Lto::None);
        assert!(["clang", "opt", "llvm-link", "llc"].map(|it| without.contains(&it)) == [true; 4]);
        assert!(!without.contains(&linker));
        let with = needs(target, Lto::Thin);
        assert_eq!(with.strip_prefix(without.as_slice()), Some(&[linker][..]));
    }
}

#[test]
fn a_host_without_c_is_told_what_to_install() {
    let hint = |target, error: &str| with_hint(target, error.to_owned()).to_string();
    for error in [
        "hosted.c:9:10: fatal error: 'errno.h' file not found",
        "/usr/bin/ld: cannot find Scrt1.o: No such file or directory",
        "/usr/bin/ld: cannot find -lgcc",
        "clang: error: unable to execute command: Executable \"ld\" doesn't exist!",
    ] {
        let hinted = hint(NativeTarget::LinuxArm64, error);
        for it in ["`gcc`", "`libc6-dev`", "`glibc-devel`", error] {
            assert!(hinted.contains(it), "{hinted}");
        }
        assert_eq!(hint(NativeTarget::MacArm64, error), error);
    }
    let other = "hosted.c:1:1: error: unknown type name 'it'";
    assert_eq!(hint(NativeTarget::LinuxArm64, other), other);
}

/// One that takes only what is on `PATH`, as this has no pin.
#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(any(target_os = "linux", target_os = "macos"), target_arch = "aarch64")
))]
fn builder(cache: &Path) -> Builder {
    let root = toml::from_str("[tools.hosts]\n[rattle]\ncommit = \"\"\nhosts = {}").unwrap();
    let tools = ToolsBundle::of(Some(&root), cache.join("snek"));
    Builder::new(cache.join("hosted"), tools).unwrap()
}

#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(any(target_os = "linux", target_os = "macos"), target_arch = "aarch64")
))]
#[test]
fn builder_compiles_and_runs_a_hosted_fixture() {
    let cache = tempfile::tempdir().unwrap();
    let builder = builder(cache.path());
    if let Err(error) = builder.tools.ready(&needs(builder.target, Lto::None)) {
        eprintln!("skipping hosted compilation fixture without LLVM: {error:#}");
        return;
    }
    let build_for = |features: &str, force| {
        builder
            .build_with(
                FIXTURE,
                "fixture::main",
                2,
                force,
                None,
                Lto::None,
                Allocator::System,
                NonZeroUsize::MIN,
                builder.machine(features).unwrap(),
                None,
            )
            .unwrap()
    };
    let build = |force| build_for("", force);
    let executable = std::thread::scope(|scope| {
        let other = scope.spawn(|| build(true));
        let executable = build(true);
        assert_eq!(other.join().unwrap(), executable);
        executable
    });
    let stamp = executable.parent().unwrap().with_extension("used");
    fs::File::open(&stamp)
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH)
        .unwrap();
    assert_eq!(build(false), executable);
    // Code for another processor is another program.
    let feature = match builder.target.is_arm() {
        true => "+sha2",
        false => "+sha",
    };
    let fast = build_for(feature, false);
    assert_ne!(fast, executable);
    assert_ne!(fs::read(&fast).unwrap(), fs::read(&executable).unwrap());
    assert_eq!(build_for(feature, false), fast);
    let other = match builder.target.is_arm() {
        true => "+aes,+sha2",
        false => "+avx2,+sha",
    };
    assert!(![&fast, &executable].contains(&&build_for(other, false)));
    assert!(stamp.metadata().unwrap().modified().unwrap() > std::time::UNIX_EPOCH);
    let prune = || {
        crate::store::collect(
            cache.path(),
            crate::store::Limits {
                age: Duration::ZERO,
                size: 0,
            },
            std::time::SystemTime::now() + Duration::from_secs(1),
            false,
        )
        .unwrap()
    };
    prune();
    assert!(executable.is_file());
    let output = Command::new(&executable).output().unwrap();
    drop(builder);
    prune();
    assert!(!executable.exists());
    assert!(output.status.success(), "{output:?}");
}

/// Runs the complete `mir2llvm/tests/hosted` package produced by the fixture generator.
/// The package is generated on x86-64 because its generator runs our tools as Rattle compiles them, which is only for x86-64,
/// then passed in through `SNEK_HOSTED_FIXTURE` for this native ARM64 integration test.
#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(any(target_os = "linux", target_os = "macos"), target_arch = "aarch64")
))]
#[test]
fn builder_matches_the_hosted_reference_fixture() {
    let Some(package) = env::var_os("SNEK_HOSTED_FIXTURE") else {
        return;
    };
    let expected = env::var_os("SNEK_HOSTED_EXPECTED").expect("hosted fixture expected path");
    let cache = tempfile::tempdir().unwrap();
    let builder = builder(cache.path());
    let executable = builder
        .build_with(
            &fs::read(package).unwrap(),
            "hosted::main",
            2,
            true,
            None,
            Lto::None,
            Allocator::System,
            NonZeroUsize::MIN,
            builder.machine("").unwrap(),
            None,
        )
        .unwrap();
    let work = tempfile::tempdir().unwrap();
    let output = Command::new(executable)
        .current_dir(work.path())
        .env("HOSTED", "a=b")
        .arg("two words")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let expected = format!("{}drop 1\n", fs::read_to_string(expected).unwrap());
    assert_eq!(str::from_utf8(&output.stdout).unwrap(), expected);
}

#[test]
fn hosted_fixture_is_a_valid_package() {
    let program = pkg::hosted(FIXTURE).unwrap();
    assert!(program.functions.contains_key("fixture::main"));
}

fn runner_fixture() -> Program {
    rattle_ir::parse::parse(
        r##"type core::slice::RefSlice<t0> { variant(non_null, usize) }
        fn snek_runner::main() -> u8 {
            term t0 = u8
            term t1 = core::slice::RefSlice<t0>
            let _0: t1
            let _1: i32
            let _2: i32
            let _3: i32
            let _4: i32
            let _5: i32
            let _6: i32
            _1 = call "snek_runner::foreign::spawn"(_0, 1:i32, 2:i32, 3:i32)
            _2 = call "snek_runner::foreign::wait"(_1)
            _3 = call "snek_runner::foreign::link"(_0, _0)
            _4 = call "snek_runner::foreign::spawn_at"(_0, _0, 1:i32, 2:i32, 3:i32)
            _5 = call "snek_runner::foreign::wait_at"(_4)
            _6 = call "snek_runner::foreign::thaw"(_0)
            return 0:u8
        }
        fn "snek_runner::foreign::spawn"(_0: t1, _1: i32, _2: i32, _3: i32) -> i32 {
            term t0 = u8
            term t1 = core::slice::RefSlice<t0>
            let _4: i32
            _4 = call "#15d65fc119ea594f"(_0, _1, _2, _3)
            return _4
        }
        fn "snek_runner::foreign::wait"(_0: i32) -> i32 {
            let _1: i32
            _1 = call "#b7e8b68afa995919"(_0)
            return _1
        }
        fn "snek_runner::foreign::link"(_0: t1, _1: t1) -> i32 {
            term t0 = u8
            term t1 = core::slice::RefSlice<t0>
            let _2: i32
            _2 = call "#b4800ec154c93d90"(_0, _1)
            return _2
        }
        fn "snek_runner::foreign::spawn_at"(_0: t1, _1: t1, _2: i32, _3: i32, _4: i32) -> i32 {
            term t0 = u8
            term t1 = core::slice::RefSlice<t0>
            let _5: i32
            _5 = call "#2010d9442e58e40d"(_0, _1, _2, _3, _4)
            return _5
        }
        fn "snek_runner::foreign::wait_at"(_0: i32) -> i32 {
            let _1: i32
            _1 = call "#751afd0782b2bf9f"(_0)
            return _1
        }
        fn "snek_runner::foreign::thaw"(_0: t1) -> i32 {
            term t0 = u8
            term t1 = core::slice::RefSlice<t0>
            let _1: i32
            _1 = call "#d550ec30fcf660"(_0)
            return _1
        }
        "##,
    )
    .unwrap()
}

fn add_test_imports(program: &mut Program, interface: &mut Interface) -> Result<CheckedBinding> {
    let imports: BTreeMap<String, String> = [
        ("snek_runner::foreign::link", "snek_runner_link"),
        ("snek_runner::foreign::spawn", "snek_runner_spawn"),
        ("snek_runner::foreign::spawn_at", "snek_runner_spawn_at"),
        ("snek_runner::foreign::thaw", "snek_runner_thaw"),
        ("snek_runner::foreign::wait", "snek_runner_wait"),
        ("snek_runner::foreign::wait_at", "snek_runner_wait_at"),
    ]
    .into_iter()
    .map(|(path, symbol)| (path.to_owned(), symbol.to_owned()))
    .collect();
    let signatures = imports
        .keys()
        .map(|path| {
            let mut declarations = runner_fixture();
            name_hosted_import(&mut declarations, path).unwrap();
            (
                path.clone(),
                hosted_signature_text(&hosted_signature(&declarations, path).unwrap()),
            )
        })
        .collect();
    add_hosted_imports(
        program,
        interface,
        &imports,
        &signatures,
        include_str!("../../../rattle/snek_runner/imports.axioms"),
    )
}

fn test_interface(program: &Program) -> Interface {
    let mut interface = Interface::default();
    for path in [
        "snek_runner::foreign::link",
        "snek_runner::foreign::spawn",
        "snek_runner::foreign::spawn_at",
        "snek_runner::foreign::thaw",
        "snek_runner::foreign::wait",
        "snek_runner::foreign::wait_at",
    ] {
        let mut declarations = program.clone();
        name_hosted_import(&mut declarations, path).unwrap();
        interface.imports.insert(
            path.to_owned(),
            hosted_signature(&declarations, path).unwrap(),
        );
    }
    interface
}

#[test]
fn snek_runner_imports_supply_mir2llvm_signatures() {
    let mut program = runner_fixture();
    let mut interface = test_interface(&program);
    let mut wrong = program.clone();
    let mut wrong_interface = test_interface(&wrong);
    let wrapper = wrong
        .functions
        .get_mut("snek_runner::foreign::spawn")
        .unwrap();
    let Statement::Call(_, _, args) = &mut wrapper.body.as_mut().unwrap()[0] else {
        unreachable!()
    };
    args.swap(1, 2);
    assert!(
        add_test_imports(&mut wrong, &mut wrong_interface)
            .unwrap_err()
            .to_string()
            .contains("unsupported foreign call")
    );
    let binding = add_test_imports(&mut program, &mut interface).unwrap();
    let request = mir2llvm::Request {
        interface: Some(&interface),
        binding: Some(&binding),
        ..mir2llvm::Request::default()
    };
    let options = NativeOptions::new(NativeTarget::LinuxArm64);
    hosted::translate_units_with_request(
        &program,
        "snek_runner::main",
        &options,
        NonZeroUsize::MIN,
        &request,
    )
    .unwrap();
}

#[test]
fn hosted_imports_insert_c_import_declarations() {
    let mut program = runner_fixture();
    let mut interface = Interface::default();
    add_test_imports(&mut program, &mut interface).unwrap();
    assert_eq!(interface.imports.len(), 6);
}

#[test]
fn hosted_driver_tree_edits_change_the_input_digest() {
    let root = tempfile::tempdir().unwrap();
    let driver = root.path().join("driver");
    fs::create_dir_all(driver.join("src")).unwrap();
    fs::write(driver.join("Cargo.toml"), b"[package]\nname = \"driver\"\n").unwrap();
    fs::write(driver.join("src/lib.rs"), b"pub fn value() -> i32 { 1 }\n").unwrap();
    let hosted = HostedInputs {
        root: root.path().to_owned(),
        imports: BTreeMap::new(),
        signatures: BTreeMap::new(),
        axioms: Vec::new(),
        c_sources: Vec::new(),
        drivers: [driver.join("Cargo.toml")].into_iter().collect(),
        libraries: Vec::new(),
        flags: Vec::new(),
    };
    let before = hosted.digest().unwrap();
    fs::write(driver.join("src/lib.rs"), b"pub fn value() -> i32 { 2 }\n").unwrap();
    assert_ne!(before, hosted.digest().unwrap());
}

#[test]
fn hosted_c_and_axiom_edits_change_the_input_digest() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("foreign.c");
    fs::write(&source, b"int value(void) { return 1; }\n").unwrap();
    let mut hosted = HostedInputs {
        root: root.path().to_owned(),
        imports: BTreeMap::new(),
        signatures: BTreeMap::new(),
        axioms: b"axiom".to_vec(),
        c_sources: vec![source],
        drivers: BTreeSet::new(),
        libraries: Vec::new(),
        flags: Vec::new(),
    };
    let before = hosted.digest().unwrap();
    hosted.axioms = b"changed".to_vec();
    assert_ne!(before, hosted.digest().unwrap());
    hosted.axioms = b"axiom".to_vec();
    fs::write(
        hosted.c_sources[0].clone(),
        b"int value(void) { return 2; }\n",
    )
    .unwrap();
    assert_ne!(before, hosted.digest().unwrap());
}

#[test]
fn snek_runner_imports_refuse_a_changed_mir_signature() {
    let mut program = runner_fixture();
    let mut interface = test_interface(&program);
    add_test_imports(&mut program, &mut interface).unwrap();
    program
        .functions
        .get_mut("snek_runner::foreign::extern-wait")
        .unwrap()
        .result = rattle_ir::syntax::Ty::Int(rattle_ir::syntax::Int::I64);
    let error = add_test_imports(&mut program, &mut interface).unwrap_err();
    assert!(error.to_string().contains("snek_runner::foreign::wait"));
    program
        .functions
        .get_mut("snek_runner::foreign::extern-wait")
        .unwrap()
        .result = rattle_ir::syntax::Ty::Int(rattle_ir::syntax::Int::I32);
    add_test_imports(&mut program, &mut interface).unwrap();
}

#[test]
fn hosted_features_are_canonical_and_known() {
    let (x64, arm64) = (NativeTarget::LinuxX64, NativeTarget::LinuxArm64);
    for (target, lists, told) in [
        (x64, &["+sha", "+sha,+avx2,-sse3", "-avx2,+sha"][..], "+sha"),
        (x64, &["+avx2", "+sse3,+avx,+avx2"], "+avx2"),
        (
            arm64,
            &["+sha2,+aes", "+crypto", "+pmull,+sha2"],
            "+aes,+sha2",
        ),
        (arm64, &["-sha2"], ""),
    ] {
        for list in lists {
            assert_eq!(canonical_features(target, list).unwrap(), told, "{list}");
        }
    }
    for (target, list) in [
        (x64, "+sha2"),
        (arm64, "+sha"),
        (x64, "+avx512f"),
        (x64, "sha"),
        (x64, "+"),
        (arm64, "+lse"),
    ] {
        let error = canonical_features(target, list).unwrap_err().to_string();
        assert!(error.starts_with("MIR2LLVM_HOSTED_FEATURES: "), "{error}");
    }
}

#[test]
fn a_builder_takes_only_its_own_target() {
    let cache = tempfile::tempdir().unwrap();
    let root = toml::from_str("[tools.hosts]\n[rattle]\ncommit = \"\"\nhosts = {}").unwrap();
    let tools = ToolsBundle::of(Some(&root), cache.path().join("snek"));
    let builder = Builder::of_arm64(cache.path().join("hosted"), tools);
    let error = builder
        .build_with(
            FIXTURE,
            "fixture::main",
            2,
            true,
            None,
            Lto::None,
            Allocator::System,
            NonZeroUsize::MIN,
            NativeTarget::LinuxX64.into(),
            None,
        )
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("linux-arm64 can't be for linux-x64"),
        "{error}"
    );
}
