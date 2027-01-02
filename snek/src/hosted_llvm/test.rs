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
        )
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("linux-arm64 can't be for linux-x64"),
        "{error}"
    );
}

#[test]
fn compile_c_command_passes_baseline_flags_for_each_hosted_target() {
    let source = Path::new("hosted.c");
    let object = Path::new("hosted.o");
    for target in [
        NativeTarget::LinuxX64,
        NativeTarget::LinuxArm64,
        NativeTarget::MacArm64,
    ] {
        let cmd = compile_c_command(target, source, object).unwrap();
        let args: Vec<_> = cmd
            .get_args()
            .map(|it| it.to_string_lossy().into_owned())
            .collect();
        for flag in hosted::baseline_flags(target) {
            assert!(
                args.iter().any(|it| it == flag),
                "{}: missing `{flag}` in {args:?}",
                target.name()
            );
        }
    }
}

/// Isolated subprocess test verifying that `Builder::versions(Lto::None)` changes when only an
/// LLVM tool's `--version` output changes (and rejects an unsupported LLVM major version).
#[cfg(unix)]
#[test]
fn builder_versions_changes_when_only_llvm_version_changes() {
    const PROBE_ENV: &str = "SNEK_TEST_HOSTED_VERSIONS_PROBE";
    if env::var_os(PROBE_ENV).is_some() {
        let cache = tempfile::tempdir().unwrap();
        let root = toml::from_str("[tools.hosts]\n[rattle]\ncommit = \"\"\nhosts = {}").unwrap();
        let tools = ToolsBundle::of(Some(&root), cache.path().join("snek"));
        let builder = Builder::of_arm64(cache.path().join("hosted"), tools);
        let path_ver = builder.path_versions(Lto::None);
        match builder.versions(Lto::None) {
            Ok(digest) => {
                assert_eq!(path_ver, Some(digest));
                println!("DIGEST:{digest}");
            }
            Err(error) => {
                assert_eq!(path_ver, None);
                eprintln!("ERROR:{error:#}");
                std::process::exit(2);
            }
        }
        return;
    }

    let root = tempfile::tempdir().unwrap();
    let install_stubs = |dir: &Path, clang_ver: &str, llvm_ver: &str| {
        fs::create_dir_all(dir).unwrap();
        crate::stub::install(
            &dir.join("clang"),
            &format!("echo 'clang version {clang_ver}'\n"),
        )
        .unwrap();
        for tool in ["opt", "llvm-link", "llc"] {
            crate::stub::install(
                &dir.join(tool),
                &format!("echo 'LLVM version {llvm_ver}'\n"),
            )
            .unwrap();
        }
    };

    let v1_dir = root.path().join("v1");
    let v2_dir = root.path().join("v2");
    let old_dir = root.path().join("old");
    install_stubs(&v1_dir, "23.1.6", "23.1.6");
    install_stubs(&v2_dir, "23.1.7", "23.1.6");
    install_stubs(&old_dir, "22.1.0", "22.1.0");

    let run_probe = |bin: &Path| {
        std::process::Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "--nocapture",
                "hosted_llvm::test::builder_versions_changes_when_only_llvm_version_changes",
            ])
            .env(PROBE_ENV, "1")
            .env("PATH", bin)
            .env_remove(tools::PLAIN_CLANG)
            .output()
            .unwrap()
    };

    let parse_digest = |output: &std::process::Output| -> String {
        assert!(output.status.success(), "{output:?}");
        let stdout = String::from_utf8_lossy(&output.stdout);
        stdout
            .lines()
            .find_map(|line| line.strip_prefix("DIGEST:"))
            .unwrap_or_else(|| panic!("missing DIGEST line in {stdout}"))
            .to_owned()
    };

    let d1 = parse_digest(&run_probe(&v1_dir));
    let d1_again = parse_digest(&run_probe(&v1_dir));
    let d2 = parse_digest(&run_probe(&v2_dir));
    assert_eq!(d1, d1_again);
    assert_ne!(d1, d2, "LLVM patch version change must change versions()");

    // Negative control: unsupported LLVM version must fail closed.
    let bad = run_probe(&old_dir);
    assert!(!bad.status.success(), "LLVM 22 must be rejected: {bad:?}");
}
