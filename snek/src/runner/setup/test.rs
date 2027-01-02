use super::*;

#[test]
fn failed_publication_removes_the_staging_directory() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("runner");
    fs::write(dir.with_extension("old"), "not a directory").unwrap();
    let staged = tempfile::Builder::new()
        .prefix(".install.")
        .tempdir_in(root.path())
        .unwrap();
    let path = staged.path().to_owned();
    assert!(publish(staged, &dir).is_err());
    assert!(!path.exists());
}

#[test]
fn loading_a_runner_during_replacement_sees_the_complete_install() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("runner");
    let lock = crate::store::open_lock(dir.with_extension("lock")).unwrap();
    lock.lock().unwrap();
    let installed = tempfile::tempdir_in(root.path()).unwrap();
    let program = installed.path().join("snek_runner");
    fs::write(&program, "replacement").unwrap();
    crate::store::set_mode(&program, 0o755).unwrap();
    let digest = hash(&program).unwrap();
    let hints = vec![7; (READERS - 1) * 32];
    let seal = Digest::of_parts([digest.as_bytes(), &hints]);
    fs::write(installed.path().join("states"), &hints).unwrap();
    fs::write(installed.path().join("sha256"), seal.as_bytes()).unwrap();
    std::thread::scope(|scope| {
        let (start, started) = std::sync::mpsc::sync_channel(0);
        let dir = &dir;
        let copy = root.path().join("copy");
        let read = scope.spawn(move || {
            start.send(()).unwrap();
            loaded(dir, Some(&copy)).unwrap()
        });
        started.recv().unwrap();
        publish(installed, dir).unwrap();
        lock.unlock().unwrap();
        let checked = read.join().unwrap();
        assert_eq!((checked.digest, checked.hints), (digest, hints));
    });
}

#[test]
fn setup_rejects_replaced_or_missing_printing_helpers() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    let program = dir.join("snek_runner");
    fs::write(&program, "runner").unwrap();
    crate::store::set_mode(&program, 0o755).unwrap();
    let hints = vec![7; (READERS - 1) * 32];
    fs::write(dir.join("states"), &hints).unwrap();
    let helper = dir.join("mirtext");
    fs::write(&helper, "original").unwrap();
    let seal = Installed::read(dir, hash(&program).unwrap(), hints)
        .unwrap()
        .seal();
    fs::write(dir.join("sha256"), seal.as_bytes()).unwrap();
    assert_eq!(
        loaded_locked(dir, None).unwrap().printers["mirtext"],
        b"original"
    );
    fs::write(&helper, "modified").unwrap();
    let refused = || {
        assert!(
            loaded_locked(dir, None)
                .err()
                .unwrap()
                .to_string()
                .contains("printing helper changed")
        )
    };
    refused();
    fs::remove_file(helper).unwrap();
    refused();
}

#[test]
fn runner_labels_distinguish_verified_native_and_unproved_hosted() {
    assert_eq!(label(true), "native (verified) runner");
    assert_eq!(label(false), "hosted (unproved) runner");
}

#[test]
fn runner_key_changes_when_only_tool_version_changes() {
    let pins = Pins {
        commit: "0".repeat(40),
        compiler: Digest::of(b"compiler"),
        stdlib_hash: "stdlib".to_owned(),
        manifest: None,
        stdlib_url: None,
        stdlib: PathBuf::from("stdlib"),
        checkout: PathBuf::from("checkout"),
        shell: String::new(),
    };
    let sandbox = Digest::of(b"sandbox");
    let v1 = Digest::of(b"llvm-23.1.6");
    let v2 = Digest::of(b"llvm-23.1.7");

    for is_native in [true, false] {
        assert_eq!(
            key_for(&pins, sandbox, v1, is_native),
            key_for(&pins, sandbox, v1, is_native)
        );
        assert_ne!(
            key_for(&pins, sandbox, v1, is_native),
            key_for(&pins, sandbox, v2, is_native),
            "changing only tool_versions must change the runner cache key (is_native={is_native})"
        );
    }
    assert_ne!(
        key_for(&pins, sandbox, v1, true),
        key_for(&pins, sandbox, v1, false)
    );
}

#[cfg(unix)]
#[test]
fn cc_version_changes_key_and_fails_on_nonzero_exit() {
    let root = tempfile::tempdir().unwrap();
    let cc1 = root.path().join("cc1");
    let cc2 = root.path().join("cc2");
    let bad = root.path().join("cc-bad");
    crate::stub::install(&cc1, "echo 'gcc (GCC) 15.2.0'\n").unwrap();
    crate::stub::install(&cc2, "echo 'gcc (GCC) 16.2.0'\n").unwrap();
    crate::stub::install(&bad, "exit 1\n").unwrap();

    let v1 = cc_version(cc1.as_os_str()).unwrap();
    let v2 = cc_version(cc2.as_os_str()).unwrap();
    assert_eq!(v1, cc_version(cc1.as_os_str()).unwrap());
    assert_ne!(v1, v2);
    assert!(cc_version(bad.as_os_str()).is_err());

    let pins = Pins {
        commit: "0".repeat(40),
        compiler: Digest::of(b"compiler"),
        stdlib_hash: "stdlib".to_owned(),
        manifest: None,
        stdlib_url: None,
        stdlib: PathBuf::from("stdlib"),
        checkout: PathBuf::from("checkout"),
        shell: String::new(),
    };
    let sandbox = Digest::of(b"sandbox");
    assert_ne!(
        key_for(&pins, sandbox, v1, true),
        key_for(&pins, sandbox, v2, true)
    );
}

#[test]
fn resolve_key_uses_recorded_install_without_live_tools_but_invalidates_on_upgrade() {
    let root = tempfile::tempdir().unwrap();
    let runners = root.path();
    let pins = Pins {
        commit: "0".repeat(40),
        compiler: Digest::of(b"compiler"),
        stdlib_hash: "stdlib".to_owned(),
        manifest: None,
        stdlib_url: None,
        stdlib: PathBuf::from("stdlib"),
        checkout: PathBuf::from("checkout"),
        shell: String::new(),
    };
    let sandbox = Digest::of(b"sandbox");
    let v1 = Digest::of(b"llvm-23.1.6");
    let v2 = Digest::of(b"llvm-23.1.7");
    let pin_a = Digest::of(b"tools-bundle-a");
    let pin_b = Digest::of(b"tools-bundle-b");

    for is_native in [true, false] {
        // Before install, lacking live tools resolves to None (fails closed as missing).
        assert_eq!(
            resolve_key(runners, &pins, sandbox, None, None, is_native),
            None
        );

        let k1 = key_for(&pins, sandbox, v1, is_native);
        let k2 = key_for(&pins, sandbox, v2, is_native);
        let base = base_key_for(&pins, sandbox, is_native);
        record_installed(runners, base, Recorded::Path(k1)).unwrap();

        // Post-setup without live tools (e.g. standalone.sh with failing LLVM stubs) finds k1.
        assert_eq!(
            resolve_key(runners, &pins, sandbox, None, None, is_native),
            Some(k1)
        );
        // Even if the repo also has a bundle pin, a PATH-installed runner is reused without downloading.
        assert_eq!(
            resolve_key(runners, &pins, sandbox, None, Some(pin_a), is_native),
            Some(k1)
        );
        // With the same live tools, resolves to k1.
        assert_eq!(
            resolve_key(runners, &pins, sandbox, Some(v1), None, is_native),
            Some(k1)
        );
        // With upgraded live tools, resolves to k2 (NOT the recorded k1), invalidating the cache.
        assert_eq!(
            resolve_key(runners, &pins, sandbox, Some(v2), None, is_native),
            Some(k2)
        );
    }

    // A bundle-installed ARM64 runner must only be reused when the active [tools.hosts] pin matches.
    let base = base_key_for(&pins, sandbox, false);
    let k_bundle_a = key_for(&pins, sandbox, pin_a, false);
    record_installed(
        runners,
        base,
        Recorded::Bundle {
            pin: pin_a,
            key: k_bundle_a,
        },
    )
    .unwrap();
    assert_eq!(
        resolve_key(runners, &pins, sandbox, None, Some(pin_a), false),
        Some(k_bundle_a)
    );
    // Changing only the bundle pin (or removing it) with no live LLVM tools must invalidate the cache.
    assert_eq!(
        resolve_key(runners, &pins, sandbox, None, Some(pin_b), false),
        None
    );
    assert_eq!(
        resolve_key(runners, &pins, sandbox, None, None, false),
        None
    );
}
