use super::*;

/// A cache with a bundle that has this in its compiler, and pins for it.
fn bundled(folder: &Path, compiler: &str) -> (PathBuf, Pins) {
    let made = folder.join("made/stdlib");
    fs::create_dir_all(&made).unwrap();
    fs::write(made.join("rattle"), compiler).unwrap();
    let tar = folder.join("stdlib.tar");
    let mut archive = tar::Builder::new(File::create(&tar).unwrap());
    archive.append_dir_all("stdlib", &made).unwrap();
    archive.finish().unwrap();
    let bundle = folder.join("stdlib.tar.zst");
    let packed = zstd::encode_all(&fs::read(tar).unwrap()[..], 1).unwrap();
    fs::write(&bundle, &packed).unwrap();
    let pins = Pins {
        commit: "0".repeat(40),
        compiler: Digest::of(compiler.as_bytes()),
        stdlib_hash: Digest::of(&packed).to_string(),
        manifest: Some(contents(&made, None).unwrap()),
        stdlib_url: None,
        stdlib: folder.join("cache/stdlib-0"),
        checkout: folder.join("cache/src"),
        shell: String::new(),
    };
    (bundle, pins)
}

#[test]
fn a_bundle_needs_its_pinned_hash() {
    let folder = tempfile::tempdir().unwrap();
    let (bundle, pins) = bundled(folder.path(), "compiler");
    let work = folder.path().join("work");
    fs::create_dir(&work).unwrap();
    unpack(&bundle, &pins, &work).unwrap();
    assert_eq!(fs::read(work.join("stdlib/rattle")).unwrap(), b"compiler");

    let (other, _) = bundled(folder.path(), "another");
    fs::remove_dir_all(work.join("stdlib")).unwrap();
    let refused = unpack(&other, &pins, &work).unwrap_err().to_string();
    assert!(refused.contains("not the pinned"), "{refused}");
    assert!(!work.join("stdlib").exists());
}

#[test]
fn what_another_run_put_in_place_stays() {
    let folder = tempfile::tempdir().unwrap();
    let [ours, theirs] = ["ours", "theirs"].map(|it| folder.path().join(it));
    for it in [&ours, &theirs] {
        fs::create_dir(it).unwrap();
        fs::write(it.join("file"), it.file_name().unwrap().as_encoded_bytes()).unwrap();
    }
    settle(&ours, &theirs).unwrap();
    assert_eq!(fs::read(theirs.join("file")).unwrap(), b"theirs");
    settle(&ours, &folder.path().join("free")).unwrap();
    assert!(!ours.exists());
    assert!(settle(&ours, &folder.path().join("none")).is_err());
}

#[cfg(unix)]
#[test]
fn partial_freeze_failure_leaves_the_staging_tree_removable() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let work = root.path().join("work.partial");
    let locked = work.join("locked");
    fs::create_dir_all(&locked).unwrap();
    let frozen = work.join("frozen");
    fs::create_dir_all(&frozen).unwrap();
    fs::write(frozen.join("file"), b"bytes").unwrap();
    freeze_root(&frozen).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    // A privileged account can still enumerate a mode-000 directory.
    if fs::read_dir(&locked).is_ok() {
        thaw(&work).unwrap();
    } else {
        assert!(settle(&work, &root.path().join("installed")).is_err());
        assert_ne!(frozen.metadata().unwrap().permissions().mode() & 0o200, 0);
    }
    fs::remove_dir_all(work).unwrap();
}

#[test]
fn a_bundle_that_is_here_needs_the_pinned_compiler() {
    let folder = tempfile::tempdir().unwrap();
    let (_, mut pins) = bundled(folder.path(), "compiler");
    fs::create_dir_all(&pins.checkout).unwrap();
    fs::rename(folder.path().join("made/stdlib"), &pins.stdlib).unwrap();
    let store = Store::open(folder.path(), std::time::SystemTime::now()).unwrap();
    fetch(&pins, &store).unwrap();
    assert!(
        folder
            .path()
            .join(format!("rattle/{}.used", pins.commit))
            .is_file()
    );
    pins.compiler = Digest::of(b"another");
    let refused = fetch(&pins, &store).unwrap_err().to_string();
    assert!(refused.contains("not the pinned"), "{refused}");
}

#[cfg(unix)]
#[test]
fn setup_names_every_program_that_is_missing() {
    use std::os::unix::fs::PermissionsExt;
    let folder = tempfile::tempdir().unwrap();
    let (_, pins) = bundled(folder.path(), "compiler");
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    let refused = |is_proving| {
        check_programs_for(
            &pins,
            is_proving,
            bin.as_os_str(),
            RunnerHost::NativeX64,
            ToolsSupply::PathOnly,
            None,
            None,
        )
        .err()
        .map(|it| it.to_string())
        .unwrap_or_default()
    };
    let named = |said: &str| ["`curl`,", "`git`,", "`cc`,"].map(|it| said.contains(it));
    assert_eq!(named(&refused(true)), [true, true, true]);
    assert!(refused(true).contains("native (verified) runner"));
    assert!(refused(true).contains("build-essential"));
    // Only the native runner needs a C compiler.
    assert_eq!(named(&refused(false)), [true, true, false]);

    for name in ["curl", "git", "cc"] {
        fs::write(bin.join(name), "").unwrap();
    }
    // What can't run is no program.
    assert_eq!(named(&refused(true)), [true, true, true]);
    let allow = |name: &str| {
        fs::set_permissions(bin.join(name), fs::Permissions::from_mode(0o755)).unwrap();
    };
    allow("curl");
    allow("git");
    assert_eq!(named(&refused(true)), [false, false, true]);
    assert_eq!(refused(false), "");
    allow("cc");
    assert_eq!(refused(true), "");

    // What is here is neither downloaded nor cloned again.
    fs::create_dir_all(&pins.stdlib).unwrap();
    fs::create_dir_all(&pins.checkout).unwrap();
    check_programs_for(
        &pins,
        false,
        OsStr::new(""),
        RunnerHost::NativeX64,
        ToolsSupply::PathOnly,
        None,
        None,
    )
    .unwrap();
}

#[cfg(all(unix, feature = "llvm"))]
#[test]
fn hosted_linux_arm64_checks_llvm_tools_not_cc() {
    let folder = tempfile::tempdir().unwrap();
    let (_, pins) = bundled(folder.path(), "compiler");
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();

    let run = |is_proving, supply, plain: Option<&OsStr>| {
        check_programs_for(
            &pins,
            is_proving,
            bin.as_os_str(),
            RunnerHost::HostedLinuxArm64,
            supply,
            plain,
            None,
        )
        .err()
        .map(|it| it.to_string())
        .unwrap_or_default()
    };

    // Without LLVM tools, ARM64 names each hosted_llvm tool and "hosted (unproved) runner", never `cc`.
    let err = run(true, ToolsSupply::PathOnly, None);
    for tool in [
        "`curl`,",
        "`git`,",
        "`clang`,",
        "`opt`,",
        "`llvm-link`,",
        "`llc`,",
    ] {
        assert!(err.contains(tool), "missing {tool} in:\n{err}");
    }
    assert!(err.contains("hosted (unproved) runner"), "{err}");
    assert!(!err.contains("`cc`"), "ARM64 must not ask for cc:\n{err}");
    assert!(
        !err.contains("macOS SDK"),
        "Linux ARM64 must not ask for macOS SDK:\n{err}"
    );

    // `cc` alone does not satisfy ARM64; curl + git without LLVM still fails.
    for name in ["curl", "git", "cc"] {
        crate::stub::install(&bin.join(name), "exit 0\n").unwrap();
    }
    assert_eq!(run(false, ToolsSupply::PathOnly, None), "");
    let err = run(true, ToolsSupply::PathOnly, None);
    assert!(err.contains("`clang`,"), "{err}");

    // Negative control: wrong LLVM major version or Apple clang must be rejected.
    crate::stub::install(&bin.join("clang"), "echo 'Apple clang version 23.0.0'\n").unwrap();
    for tool in ["opt", "llvm-link", "llc"] {
        crate::stub::install(&bin.join(tool), "echo 'LLVM version 22.1.0'\n").unwrap();
    }
    let err = run(true, ToolsSupply::PathOnly, None);
    for tool in ["`clang`,", "`opt`,", "`llvm-link`,", "`llc`,"] {
        assert!(
            err.contains(tool),
            "expected wrong-version rejection for {tool}:\n{err}"
        );
    }
    assert!(err.contains("unsupported version"), "{err}");

    // Valid LLVM 23 tools pass even after removing `cc`.
    fs::remove_file(bin.join("cc")).unwrap();
    crate::stub::install(&bin.join("clang"), "echo 'clang version 23.1.6'\n").unwrap();
    for tool in ["opt", "llvm-link", "llc"] {
        crate::stub::install(&bin.join(tool), "echo 'LLVM version 23.1.6'\n").unwrap();
    }
    assert_eq!(run(true, ToolsSupply::PathOnly, None), "");

    // Negative control: bad MIR2LLVM_CLANG is rejected; valid LLVM 23 MIR2LLVM_CLANG passes.
    let bad_plain = folder.path().join("bad-clang");
    crate::stub::install(&bad_plain, "echo 'clang version 18.1.3'\n").unwrap();
    let err = run(true, ToolsSupply::PathOnly, Some(bad_plain.as_os_str()));
    assert!(err.contains("MIR2LLVM_CLANG"), "{err}");
    let good_plain = folder.path().join("good-clang");
    crate::stub::install(&good_plain, "echo 'clang version 23.1.6'\n").unwrap();
    assert_eq!(
        run(true, ToolsSupply::PathOnly, Some(good_plain.as_os_str())),
        ""
    );

    // With a downloadable or cached bundle, missing LLVM tools on PATH are allowed
    // (Downloadable requires curl when tools are missing; Cached does not).
    for tool in ["clang", "opt", "llvm-link", "llc"] {
        fs::remove_file(bin.join(tool)).unwrap();
    }
    fs::create_dir_all(&pins.stdlib).unwrap();
    fs::create_dir_all(&pins.checkout).unwrap();
    assert_eq!(run(true, ToolsSupply::Downloadable, None), "");
    fs::remove_file(bin.join("curl")).unwrap();
    let err = run(true, ToolsSupply::Downloadable, None);
    assert!(err.contains("`curl`,"), "{err}");
    assert_eq!(run(true, ToolsSupply::Cached, None), "");
}

#[cfg(all(unix, feature = "llvm"))]
#[test]
fn hosted_mac_arm64_checks_llvm_and_macos_sdk() {
    let folder = tempfile::tempdir().unwrap();
    let (_, pins) = bundled(folder.path(), "compiler");
    fs::create_dir_all(&pins.stdlib).unwrap();
    fs::create_dir_all(&pins.checkout).unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    crate::stub::install(&bin.join("git"), "exit 0\n").unwrap();
    crate::stub::install(&bin.join("clang"), "echo 'clang version 23.1.6'\n").unwrap();
    for tool in ["opt", "llvm-link", "llc"] {
        crate::stub::install(&bin.join(tool), "echo 'LLVM version 23.1.6'\n").unwrap();
    }

    let run = |is_proving, sdkroot: Option<&OsStr>| {
        check_programs_for(
            &pins,
            is_proving,
            bin.as_os_str(),
            RunnerHost::HostedMacArm64,
            ToolsSupply::PathOnly,
            None,
            sdkroot,
        )
        .err()
        .map(|it| it.to_string())
        .unwrap_or_default()
    };

    // Missing both SDKROOT and xcrun fails with SDK diagnostic and "hosted (unproved) runner".
    let err = run(true, None);
    assert!(err.contains("macOS SDK"), "{err}");
    assert!(err.contains("xcode-select --install"), "{err}");
    assert!(err.contains("hosted (unproved) runner"), "{err}");
    assert!(!err.contains("`cc`"), "{err}");
    assert_eq!(run(false, None), "");

    // Negative controls: failing xcrun or nonexistent SDK path are rejected.
    crate::stub::install(&bin.join("xcrun"), "exit 1\n").unwrap();
    assert!(run(true, None).contains("macOS SDK"));

    let missing_sdk = folder.path().join("no-such-sdk");
    crate::stub::install(
        &bin.join("xcrun"),
        &format!("echo '{}'\n", missing_sdk.display()),
    )
    .unwrap();
    assert!(run(true, None).contains("macOS SDK"));
    assert!(run(true, Some(missing_sdk.as_os_str())).contains("macOS SDK"));

    // Positive checks: valid SDK via xcrun or via SDKROOT passes.
    let real_sdk = folder.path().join("MacOSX.sdk");
    fs::create_dir(&real_sdk).unwrap();
    crate::stub::install(
        &bin.join("xcrun"),
        &format!("echo '{}'\n", real_sdk.display()),
    )
    .unwrap();
    assert_eq!(run(true, None), "");

    // Negative control: invalid non-empty SDKROOT must fail closed even when xcrun succeeds.
    assert!(run(true, Some(missing_sdk.as_os_str())).contains("macOS SDK"));

    fs::remove_file(bin.join("xcrun")).unwrap();
    assert_eq!(run(true, Some(real_sdk.as_os_str())), "");
}

#[test]
fn a_changed_library_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().join("made/stdlib");
    fs::create_dir_all(root.join("checked_logic")).unwrap();
    fs::create_dir_all(root.join("crates")).unwrap();
    fs::write(root.join("checked_logic/A.antt"), "a").unwrap();
    fs::write(root.join("crates/core.theorem"), "t").unwrap();
    let (_, mut pins) = bundled(folder.path(), "compiler");
    let seen = Seen::new(folder.path().join("seen"));
    // A look has to find the same, also after it has seen the files.
    let is_whole = || {
        let whole = verify_files(&pins, &root, None).is_ok();
        assert_eq!(verify_files(&pins, &root, Some(&seen)).is_ok(), whole);
        whole
    };
    assert!(is_whole() && is_whole());

    for name in ["checked_logic/A.antt", "crates/core.theorem"] {
        let path = root.join(name);
        let was = fs::read(&path).unwrap();
        fs::write(&path, "x").unwrap();
        assert!(!is_whole(), "{name}");
        fs::remove_file(&path).unwrap();
        assert!(!is_whole(), "{name} is gone");
        // Even one to the right bytes, as whoever owns those can change them later.
        #[cfg(unix)]
        {
            let elsewhere = folder.path().join("elsewhere");
            fs::write(&elsewhere, &was).unwrap();
            std::os::unix::fs::symlink(&elsewhere, &path).unwrap();
            assert!(!is_whole(), "{name} is a link");
            fs::remove_file(&path).unwrap();
        }
        fs::write(&path, was).unwrap();
        assert!(is_whole());
    }
    fs::write(root.join("crates/more.theorem"), "").unwrap();
    assert!(!is_whole(), "one more file");
    fs::remove_file(root.join("crates/more.theorem")).unwrap();

    pins.manifest = None;
    let refused = format!("{:#}", verify_files(&pins, &root, None).unwrap_err());
    assert!(refused.contains("no `manifest` beside"), "{refused}");
}

/// What a disk loses changes no stamp. Only the bytes show it, and a run reads those once.
#[cfg(unix)]
#[test]
fn a_look_goes_by_stamps_and_a_confirmation_by_bytes() {
    let folder = tempfile::tempdir().unwrap();
    let (_, mut pins) = bundled(folder.path(), "compiler");
    pins.stdlib = folder.path().join("made/stdlib");
    let path = pins.stdlib.join("A.antt");
    fs::write(&path, "a").unwrap();
    pins.manifest = Some(contents(&pins.stdlib, None).unwrap());
    let whole = file(&path, None).unwrap();

    let seen = Seen::new(folder.path().join("seen"));
    let library = Library::new(pins);
    fs::write(&path, "b").unwrap();
    assert!(library.look(&seen).is_err());
    let name = Digest::of_parts([b"pieces".as_slice(), path.as_os_str().as_encoded_bytes()]);
    seen.note(name, Stamp::of(&fs::metadata(&path).unwrap()), whole);
    library.look(&seen).unwrap();
    for _ in 0..2 {
        let refused = library.confirm().unwrap_err().to_string();
        assert!(refused.contains("differs from the pinned"), "{refused}");
    }
    fs::write(&path, "a").unwrap();
    library.confirm().unwrap();
}

/// The hash as its definition has it, which is what the Rattle in `library.rt` computes too.
#[test]
fn a_file_is_hashed_in_pieces() {
    let folder = tempfile::tempdir().unwrap();
    let piece = usize::try_from(PIECE).unwrap();
    let parts = |sizes: &[usize]| -> Vec<u8> {
        let each = sizes.iter().map(|it| Digest::of(&vec![7; *it]));
        each.flat_map(|it| it.as_bytes().to_vec()).collect()
    };
    let path = folder.path().join("a");
    for (size, sizes) in [
        (0, &[0][..]),
        (3, &[3]),
        (piece, &[piece]),
        (piece + 1, &[piece, 1]),
        (2 * piece, &[piece, piece]),
    ] {
        fs::write(&path, vec![7; size]).unwrap();
        let own = Digest::of(&parts(sizes));
        assert_eq!(file(&path, None).unwrap(), own, "{size}");
        let whole = Digest::of_parts([b"a".as_slice(), own.as_bytes()]);
        assert_eq!(contents(folder.path(), None).unwrap(), whole, "{size}");
    }
}
