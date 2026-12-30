use super::*;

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
fn an_empty_path_names_each_missing_tool() {
    let path = tempfile::tempdir().unwrap();
    let error = check_tools(NativeTarget::LinuxArm64, Lto::None, Some(path.path()))
        .unwrap_err()
        .to_string();
    assert!(error.contains("clang"), "{error}");
    assert!(error.contains("opt (LLVM"), "{error}");
    assert!(error.contains("llvm-link (LLVM"), "{error}");
    assert!(error.contains("llc (LLVM"), "{error}");
    assert!(error.contains("LLVM 23"), "{error}");
    assert!(!error.contains("ld.lld"), "{error}");
    assert!(!error.contains("llvm-lto2"), "{error}");
}

#[cfg(unix)]
#[test]
fn only_thinlto_needs_the_targets_linker() {
    let path = tempfile::tempdir().unwrap();
    let install = |name: &str, args: &str| {
        let tool = path.path().join(name);
        let script = format!("[ \"$*\" = '{args}' ] || exit 1\necho LLVM version {LLVM_MAJOR}.0\n");
        crate::stub::install(&tool, &script).unwrap();
    };
    for name in ["clang", "opt", "llvm-link", "llc"] {
        install(name, "--version");
    }
    for (target, linker, args) in [
        (NativeTarget::LinuxArm64, "ld.lld", "--version"),
        (NativeTarget::MacArm64, "llvm-lto2", "run --version"),
    ] {
        let check = |lto| check_tools(target, lto, Some(path.path()));
        check(Lto::None).unwrap();
        let error = check(Lto::Thin).unwrap_err().to_string();
        assert!(error.contains(linker), "{error}");
        install(linker, args);
        check(Lto::Thin).unwrap();
        fs::remove_file(path.path().join(linker)).unwrap();
    }
}

#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(any(target_os = "linux", target_os = "macos"), target_arch = "aarch64")
))]
#[test]
fn builder_compiles_and_runs_a_hosted_fixture() {
    if let Err(error) = check_tools(NativeTarget::host().unwrap(), Lto::None, None) {
        eprintln!("skipping hosted compilation fixture without LLVM: {error}");
        return;
    }
    let cache = tempfile::tempdir().unwrap();
    let builder = Builder::new(cache.path().to_owned()).unwrap();
    let executable = builder
        .build_with(
            FIXTURE,
            "fixture::main",
            2,
            true,
            None,
            Lto::None,
            Allocator::System,
            NonZeroUsize::MIN,
        )
        .unwrap();
    let output = Command::new(executable).output().unwrap();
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
    check_tools(NativeTarget::host().unwrap(), Lto::None, None)
        .expect("the hosted fixture test requires LLVM 23");
    let cache = tempfile::tempdir().unwrap();
    let builder = Builder::new(cache.path().to_owned()).unwrap();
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

#[test]
fn snek_runner_imports_supply_mir2llvm_signatures() {
    let mut interface = Interface::default();
    let mut program = runner_fixture();
    let mut wrong = program.clone();
    let wrapper = wrong
        .functions
        .get_mut("snek_runner::foreign::spawn")
        .unwrap();
    let Statement::Call(_, _, args) = &mut wrapper.body.as_mut().unwrap()[0] else {
        unreachable!()
    };
    args.swap(1, 2);
    assert!(
        add_snek_runner_imports(&mut wrong, &mut interface)
            .unwrap_err()
            .to_string()
            .contains("unsupported foreign call")
    );
    let binding = add_snek_runner_imports(&mut program, &mut interface).unwrap();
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
fn snek_runner_imports_refuse_a_changed_mir_signature() {
    let mut interface = Interface::default();
    let mut program = runner_fixture();
    add_snek_runner_imports(&mut program, &mut interface).unwrap();
    program
        .functions
        .get_mut("snek_runner::foreign::extern-wait")
        .unwrap()
        .result = rattle_ir::syntax::Ty::Int(rattle_ir::syntax::Int::I64);
    let error = add_snek_runner_imports(&mut program, &mut interface).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("snek_runner::foreign::extern-wait")
    );
    program
        .functions
        .get_mut("snek_runner::foreign::extern-wait")
        .unwrap()
        .result = rattle_ir::syntax::Ty::Int(rattle_ir::syntax::Int::I32);
    add_snek_runner_imports(&mut program, &mut interface).unwrap();
}
