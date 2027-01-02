use super::*;

/// Stages below `root`, with an empty stdlib and checkout.
#[cfg(unix)]
pub(crate) fn sealed(root: &Path) -> Result<Sealed> {
    let sealed = Sealed {
        stdlib: root.join("stdlib"),
        checkout: root.join("checkout"),
        commit: String::new(),
        work_root: root.to_owned(),
        worker: Digest::of(b"test worker"),
        image_tools: Digest::of(&[]),
        source: Digest::of(&[]),
    };
    fs::create_dir(&sealed.stdlib)?;
    fs::create_dir(&sealed.checkout)?;
    Ok(sealed)
}

#[test]
fn missing_image_tools_have_a_stable_digest() {
    let folder = tempfile::tempdir().unwrap();
    let program = folder.path().join("missing-image-tool");
    let program = program.to_string_lossy();
    assert_eq!(
        tool_version(&program, &[]).unwrap(),
        Digest::of_parts([b"missing".as_slice(), program.as_bytes()])
    );
}

#[cfg(target_os = "macos")]
fn macos_ld_version_probe_uses_architecture() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let program = folder.path().join("ld");
    fs::write(
        &program,
        "#!/bin/sh\ntest \"$*\" = '-arch arm64 -v -r -o /dev/null' || exit 2\nprintf '%s\\n' 'Apple ld version'\n",
    )?;
    mode(&program, 0o755)?;
    let args = ["-arch", "arm64", "-v", "-r", "-o", "/dev/null"];
    assert_eq!(&args[..5], MACOS_LD_VERSION_FLAGS);
    let digest = tool_version(program.to_str().unwrap(), &args)?;
    assert_eq!(
        digest,
        Digest::of_parts([b"Apple ld version\n".as_slice(), b"".as_slice()])
    );
    Ok(())
}

#[test]
#[cfg(target_os = "macos")]
fn macos_ld_version_probe_succeeds() -> Result<()> {
    let missing = "/missing/snek-test-cc";
    assert_eq!(macos_ld_version(missing)?, tool_version(missing, &[])?);
    assert_ne!(macos_ld_version("cc")?, missing_tool("cc"));
    Ok(())
}

#[cfg(unix)]
fn failing_ld_version_probe_is_rejected() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let program = folder.path().join("ld");
    fs::write(&program, "#!/bin/sh\nprintf '%s\\n' 'ld version'\nexit 7\n")?;
    mode(&program, 0o755)?;
    let error = tool_version(
        program.to_str().unwrap(),
        &["-arch", "arm64", "-v", "-r", "-o", "/dev/null"],
    )
    .unwrap_err();
    let error = error.to_string();
    assert!(
        error.contains("ld failed while reading its version: 7"),
        "unexpected tool version error: {error}"
    );
    Ok(())
}

#[test]
fn relative_paths_reject_absolute_and_parent_escape() {
    assert!(relative("proofs/input").is_ok());
    assert!(relative("/proofs/input").is_err());
    assert!(relative("../input").is_err());
    assert!(relative("proofs/a/../b").is_err());
}

// A concurrent fork can inherit a lock past drop or a writable descriptor
// that makes exec fail with ETXTBSY on Linux. Run these steps in a process
// where no other tests are spawning children.
#[cfg(unix)]
#[test]
fn staged_work() -> Result<()> {
    const OWNER: &str = "SNEK_TEST_STAGED_WORK";
    if std::env::var_os(OWNER).is_some() {
        #[cfg(target_os = "macos")]
        macos_ld_version_probe_uses_architecture()?;
        failing_ld_version_probe_is_rejected()?;
        staging_hides_siblings_and_freezes_inputs()?;
        hard_links_keep_the_mode_of_the_cache()?;
        legacy_work_needs_age_and_an_idle_or_missing_lock()?;
        failed_removal_keeps_the_lock_for_the_next_sweep()?;
        hosted_steps_use_staged_tools_and_scratch_outputs()?;
        #[cfg(target_os = "linux")]
        expected_panics_require_the_backend_signal_and_message()?;
        return Ok(());
    }
    let status = Command::new(std::env::current_exe()?)
        .args(["--exact", "sandbox::test::staged_work"])
        .env(OWNER, "1")
        .status()?;
    ensure!(status.success(), "staged work tests failed: {status}");
    Ok(())
}

#[cfg(unix)]
fn hard_links_keep_the_mode_of_the_cache() -> Result<()> {
    let root = tempfile::tempdir()?;
    let sealed = sealed(root.path())?;
    let state = |path: &Path| -> Result<_> {
        let it = fs::symlink_metadata(path)?;
        Ok((it.ino(), it.nlink(), it.mode(), it.ctime(), it.ctime_nsec()))
    };
    let (program, text) = (root.path().join("program"), root.path().join("text"));
    fs::write(&program, "#!/bin/sh\nexit 3\n")?;
    mode(&program, 0o555)?;
    fs::write(&text, "text")?;
    mode(&text, 0o444)?;
    let work = sealed.stage(
        vec![
            ("proofs/program", program.clone()),
            ("proofs/text", text.clone()),
        ],
        None,
        false,
    )?;

    // Its hard link is the last change of an inode, as a chmod that sets the same bits is one too.
    let before = (state(&program)?, state(&text)?);
    assert_eq!((before.0.1, before.1.1), (2, 2));
    freeze_again(&work.path("proofs"))?;
    let output = process::output(&mut work.executable("proofs/program")?)?;
    assert_eq!(output.status.code(), Some(3));
    assert!(work.executable("proofs/text").is_err());
    assert_eq!((state(&program)?, state(&text)?), before);

    // Nothing shares this one.
    let own = work.path("tmp/own");
    fs::write(&own, "#!/bin/sh\n")?;
    work.executable("tmp/own")?;
    assert_eq!(fs::metadata(&own)?.mode() & 0o777, 0o555);

    // The stage never links a writable file, and freezing one that something else linked fails.
    let folder = root.path().join("folder");
    fs::create_dir(&folder)?;
    let writable = root.path().join("writable");
    fs::write(&writable, "")?;
    mode(&writable, 0o644)?;
    fs::hard_link(&writable, folder.join("link"))?;
    assert!(freeze(&folder).is_err());
    assert_eq!(fs::metadata(&writable)?.mode() & 0o777, 0o644);
    Ok(())
}

/// Freezes the files of a folder that is frozen.
#[cfg(unix)]
fn freeze_again(folder: &Path) -> Result<()> {
    mode(folder, 0o755)?;
    freeze(folder)
}

#[cfg(unix)]
fn staging_hides_siblings_and_freezes_inputs() -> Result<()> {
    use std::os::unix::fs::MetadataExt;
    let root = tempfile::tempdir()?;
    let sealed = Sealed {
        stdlib: root.path().join("stdlib"),
        checkout: root.path().join("checkout"),
        commit: "commit".to_owned(),
        work_root: root.path().to_owned(),
        worker: Digest::of(b"test worker"),
        image_tools: Digest::of(&[]),
        source: Digest::of(&[]),
    };
    fs::create_dir(&sealed.stdlib)?;
    fs::create_dir(&sealed.checkout)?;
    let compiler = sealed.stdlib.join("rattle");
    fs::write(&compiler, b"#!/bin/sh\n[ \"$HOME:$TMPDIR:$RATTLE_COMMIT\" = home:tmp:commit ] || exit 1\ntest -e crates/example/src/sibling.rt || { echo sibling.rt >&2; exit 7; }\n")?;
    mode(&compiler, 0o755)?;
    fs::write(sealed.checkout.join("library"), "private")?;
    freeze(&sealed.stdlib)?;
    freeze(&sealed.checkout)?;

    let source = root.path().join("main.rt");
    fs::write(&source, "input")?;
    mode(&source, 0o444)?;
    fs::write(root.path().join("sibling.rt"), "undeclared\n")?;
    let input = "crates/example/src/main.rt";
    assert!(
        sealed
            .stage(vec![(".lock", source.clone())], None, false)
            .is_err()
    );
    let work = sealed.stage(vec![(input, source.clone())], None, true)?;
    let result = work.run(&["stdlib/rattle".into()], &[], None, None, None, None)?;
    assert_eq!(result.status, 7, "{}", result.text);
    assert!(result.outputs.is_empty());
    assert!(result.text.contains("sibling.rt"));
    assert_eq!(
        fs::metadata(&source)?.ino(),
        fs::metadata(work.path(input))?.ino()
    );
    for (path, bits, original) in [
        (input, 0o444, source),
        ("stdlib/rattle", 0o555, compiler),
        ("rattle/library", 0o444, sealed.checkout.join("library")),
    ] {
        let path = work.path(path);
        let before = fs::read(&original)?;
        assert_eq!(fs::metadata(&path)?.mode() & 0o777, bits);
        let parent = path.parent().unwrap();
        assert_eq!(fs::metadata(parent)?.mode() & 0o777, 0o555);
        // Root can bypass the mode bits.
        if !root_user() {
            assert_eq!(
                fs::write(&path, "changed").unwrap_err().kind(),
                io::ErrorKind::PermissionDenied
            );
            assert!(File::create(parent.join("extra")).is_err());
        }
        assert_eq!(fs::read(&original)?, before);
    }
    for name in ["stdlib", "rattle"] {
        assert!(work.path(name).is_dir());
    }
    let path = work.dir.clone();
    let lock = path.with_added_extension("lock");
    assert!(lock.is_file());
    assert!(!path.join(".lock").exists());
    sweep_stale(root.path(), Duration::ZERO)?;
    assert!(path.exists());
    assert!(lock.is_file());
    drop(work);
    assert!(!path.exists());
    assert!(!lock.exists());
    thaw(root.path())?;
    Ok(())
}

#[cfg(unix)]
fn root_user() -> bool {
    // SAFETY: geteuid takes no arguments.
    unsafe { libc::geteuid() == 0 }
}

#[cfg(unix)]
fn legacy_work_needs_age_and_an_idle_or_missing_lock() -> Result<()> {
    let root = tempfile::tempdir()?;
    let lockless = root.path().join("work.1.lockless");
    let legacy = root.path().join("work.2.legacy");
    fs::create_dir_all(lockless.join("home"))?;
    fs::write(lockless.join("home/leftover"), "partial")?;
    fs::create_dir(&legacy)?;
    let lock = File::create_new(legacy.join(".lock"))?;
    sweep_stale(root.path(), LEGACY_GRACE)?;
    assert!(lockless.join("home/leftover").is_file());
    assert!(legacy.is_dir());

    lock.lock()?;
    for dir in [&lockless, &legacy] {
        File::open(dir)?.set_modified(std::time::SystemTime::UNIX_EPOCH)?;
    }
    sweep_stale(root.path(), LEGACY_GRACE)?;
    assert!(!lockless.exists());
    assert!(legacy.is_dir());
    drop(lock);
    sweep_stale(root.path(), LEGACY_GRACE)?;
    assert!(!legacy.exists());
    Ok(())
}

#[cfg(unix)]
fn failed_removal_keeps_the_lock_for_the_next_sweep() -> Result<()> {
    let root = tempfile::tempdir()?;
    let sealed = sealed(root.path())?;
    let work = sealed.stage(Vec::new(), None, false)?;
    let dir = work.dir.clone();
    let lock = dir.with_added_extension("lock");
    // Make remove_dir_all fail even as root, then restore the frozen tree.
    let saved = root.path().join("saved");
    fs::rename(&dir, &saved)?;
    fs::write(&dir, "not a directory")?;
    drop(work);
    assert!(lock.is_file());

    let orphan = root.path().join("work.3.orphan.lock");
    File::create_new(&orphan)?;
    sweep_stale(root.path(), LEGACY_GRACE)?;
    assert!(!orphan.exists());
    assert!(lock.is_file());
    assert!(dir.is_file());

    fs::remove_file(&dir)?;
    fs::rename(saved, &dir)?;
    sweep_stale(root.path(), LEGACY_GRACE)?;
    assert!(!dir.exists());
    assert!(!lock.exists());
    Ok(())
}

#[cfg(unix)]
#[test]
fn interrupt_kills_descendants_and_next_start_sweeps_work() -> Result<()> {
    use std::io::{BufRead, BufReader, Read};
    const OWNER: &str = "SNEK_TEST_GROUP_OWNER";
    if let Some(path) = std::env::var_os(OWNER) {
        let root = PathBuf::from(path);
        let source = root.join("source");
        fs::create_dir_all(&source)?;
        let sealed = Sealed {
            stdlib: source.clone(),
            checkout: source,
            commit: String::new(),
            work_root: root,
            worker: Digest::of(b"test worker"),
            image_tools: Digest::of(&[]),
            source: Digest::of(&[]),
        };
        let work = sealed.stage(Vec::new(), None, false)?;
        // Only the grandchild writes the readiness line. Its inherited stdout
        // stays open until it is killed, even after the group leader exits.
        let mut cmd = work.command("/bin/sh");
        cmd.args(["-c", "(echo ready; read -r x < tmp/hold) & wait"]);
        let fifo = std::ffi::CString::new(work.path("tmp/hold").as_os_str().as_encoded_bytes())?;
        // SAFETY: the path is NUL-terminated and valid for the call.
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
        let (mut child, mut group) = process::spawn(&mut cmd)?;
        child.wait()?;
        group.reaped();
        bail!("the step was not interrupted");
    }
    let root = tempfile::tempdir()?;
    let mut cmd = Command::new(std::env::current_exe()?);
    cmd.args([
        "interrupt_kills_descendants_and_next_start_sweeps_work",
        "--nocapture",
    ])
    .env(OWNER, root.path())
    .stdout(Stdio::piped());
    let mut child = cmd.spawn()?;
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    while !line.ends_with("ready\n") {
        line.clear();
        ensure!(out.read_line(&mut line)? > 0, "owner failed to start");
    }
    let pid = i32::try_from(child.id())?;
    // SAFETY: signal only the test process just started.
    assert_eq!(unsafe { libc::kill(pid, libc::SIGTERM) }, 0);
    assert_eq!(child.wait()?.code(), Some(128 + libc::SIGTERM));
    assert_eq!(out.read_to_end(&mut Vec::new())?, 0);
    let work_entries = || -> Result<usize> {
        Ok(fs::read_dir(root.path())?
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().starts_with("work."))
            .count())
    };
    assert_eq!(work_entries()?, 2); // The directory and its sibling lock.
    sweep_stale(root.path(), LEGACY_GRACE)?;
    assert_eq!(work_entries()?, 0);
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn inherited_group_timeout_kills_the_child() -> Result<()> {
    const OWNER: &str = "SNEK_TEST_INHERITED_TIMEOUT";
    if std::env::var_os(OWNER).is_some() {
        process::inherit_process_group()?;
        let root = tempfile::tempdir()?;
        let sealed = Sealed {
            stdlib: root.path().join("stdlib"),
            checkout: root.path().join("checkout"),
            commit: String::new(),
            work_root: root.path().to_owned(),
            worker: Digest::of(b"test worker"),
            image_tools: Digest::of(&[]),
            source: Digest::of(&[]),
        };
        fs::create_dir(&sealed.stdlib)?;
        fs::create_dir(&sealed.checkout)?;
        let work = sealed.stage(Vec::new(), None, false)?;
        let fifo = std::ffi::CString::new(work.path("tmp/hold").as_os_str().as_encoded_bytes())?;
        // SAFETY: the path is NUL-terminated and valid for the call.
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
        let mut cmd = work.command("/bin/sh");
        cmd.args(["-c", "/bin/sh -c 'read line < tmp/hold' & wait"]);
        let result =
            process::test_output_with_limit(&mut cmd, std::time::Duration::from_millis(100))?;
        assert_eq!(result.status.code(), Some(124));
        // This one outlives its parent and holds the pipes. Without a limit, only its end lets the step finish.
        let mut cmd = work.command("/bin/sh");
        cmd.args(["-c", "/bin/sh -c 'read line < tmp/hold' & echo left"]);
        let result = process::output(&mut cmd)?;
        assert!(result.status.success());
        assert_eq!(result.stdout, b"left\n");
        return Ok(());
    }
    let mut child = Command::new(std::env::current_exe()?)
        .arg("inherited_group_timeout_kills_the_child")
        .env(OWNER, "1")
        .spawn()?;
    assert_eq!(child.wait()?.code(), Some(0));
    Ok(())
}

#[test]
fn expected_panics_match_only_the_reported_message() {
    let log = b"panicked: earlier\npanicked at src/lib.rt:4:6:\nlast panicked: later\n";
    assert!(run::panic_matches(log, "6c617374"));
    assert!(!run::panic_matches(log, "6561726c696572"));
    assert!(!run::panic_matches(log, "737263"));
    assert!(run::panic_matches(b"prefix panicked: \xff\x00", "ff00"));
    assert!(!run::panic_matches(b"panicked: \x0f\xf0", "ff"));
    assert!(!run::panic_matches(b"unrelated signal", ""));
}

#[test]
fn only_the_committed_axioms_pass() -> Result<()> {
    let root = tempfile::tempdir()?;
    let sealed = Sealed {
        stdlib: root.path().join("stdlib"),
        checkout: root.path().join("checkout"),
        commit: String::new(),
        work_root: root.path().to_owned(),
        worker: Digest::of(b"test worker"),
        image_tools: Digest::of(&[]),
        source: Digest::of(&[]),
    };
    fs::create_dir(&sealed.stdlib)?;
    fs::create_dir(&sealed.checkout)?;
    let work = sealed.stage(Vec::new(), None, false)?;
    let listed = "head\n\naxiom a::f\n    pub fn f();\n";
    let committed = "head\n\naxiom a::f\n    // Why: it does.\n    pub fn f();\n";
    let mut text = String::new();
    assert_eq!(run::axioms(&work, &["tmp/committed".into()], &mut text)?, 1);
    assert!(text.contains("tmp/committed is missing"));
    text.clear();
    fs::write(work.path("tmp/committed"), "")?;
    assert_eq!(run::axioms(&work, &["tmp/committed".into()], &mut text)?, 0);
    fs::write(work.path("tmp/listed"), listed)?;
    fs::write(work.path("tmp/committed"), committed)?;
    assert_eq!(run::axioms(&work, &["tmp/committed".into()], &mut text)?, 1);
    assert!(text.contains("< axiom a::f"));
    text.clear();
    assert_eq!(
        run::axioms(
            &work,
            &["tmp/committed".into(), "tmp/listed".into()],
            &mut text
        )?,
        0
    );
    fs::write(work.path("tmp/listed"), "head\n")?;
    text.clear();
    assert_eq!(
        run::axioms(
            &work,
            &["tmp/committed".into(), "tmp/listed".into()],
            &mut text
        )?,
        1
    );
    assert!(text.contains("rests on other axioms"));
    assert!(text.contains("< axiom a::f"));
    fs::write(
        work.path("tmp/listed"),
        "head\n\naxiom b::g\n    pub fn g();\n",
    )?;
    text.clear();
    assert_eq!(
        run::axioms(
            &work,
            &["tmp/committed".into(), "tmp/listed".into()],
            &mut text
        )?,
        1
    );
    assert!(text.contains("> axiom b::g"));
    fs::remove_file(work.path("tmp/committed"))?;
    fs::write(
        work.path("tmp/listed"),
        "head\n\naxiom a::f\n    pub fn f();\n",
    )?;
    text.clear();
    assert_eq!(
        run::axioms(
            &work,
            &["tmp/committed".into(), "tmp/listed".into()],
            &mut text
        )?,
        1
    );
    assert!(text.contains("> axiom a::f"));
    Ok(())
}

#[cfg(unix)]
fn hosted_steps_use_staged_tools_and_scratch_outputs() -> Result<()> {
    let root = tempfile::tempdir()?;
    let sealed = Sealed {
        stdlib: root.path().join("stdlib"),
        checkout: root.path().join("checkout"),
        commit: String::new(),
        work_root: root.path().to_owned(),
        worker: Digest::of(b"test worker"),
        image_tools: Digest::of(&[]),
        source: Digest::of(&[]),
    };
    fs::create_dir(&sealed.stdlib)?;
    let tool = root.path().join("tool");
    fs::write(&tool, "#!/bin/sh\nprintf '%s\\n' \"$*\"\n")?;
    let join = root.path().join("join");
    fs::write(
        &join,
        "#!/bin/sh\ntest \"$*\" = 'tmp/whole app proofs/app.rtb'\n",
    )?;
    let work = sealed.stage(
        vec![
            ("proofs/mirtext", tool.clone()),
            ("proofs/join", join),
            ("proofs/.helper", tool.clone()),
        ],
        None,
        false,
    )?;
    let run = |words: &[&str], output: &str| -> Result<String> {
        let command = words.iter().copied().map(String::from).collect::<Vec<_>>();
        let done = work.run(&command, &[output.into()], None, None, None, None)?;
        assert_eq!(done.status, 0, "{}", done.text);
        Ok(fs::read_to_string(work.path(destination(output)?))?)
    };
    assert_eq!(
        run(&["copy-helper", "proofs/.helper"], "proofs/helper")?,
        fs::read_to_string(tool)?
    );
    assert_eq!(
        run(
            &["hosted-entry", "app", "app::main", "proofs/app.rtb"],
            "proofs/app.entry.json"
        )?,
        "program tmp/whole app::main os::thread_local::destroy_all\n"
    );
    assert_eq!(
        run(
            &[
                "hosted-mirtext",
                "package",
                "proofs/app.mir",
                "--",
                "app::main"
            ],
            "proofs/app.hosted.json"
        )?,
        "package proofs/app.mir -- app::main\n"
    );
    // Only the native printing step requires the crate executable.
    run(
        &["hosted-print", "digest", "app", "", "", "", "", ""],
        "proofs/app.printed",
    )?;
    assert!(
        run(
            &["print", "digest", "app", "", "", "", "", ""],
            "proofs/app.printed"
        )
        .is_err()
    );
    Ok(())
}

#[cfg(target_os = "linux")]
fn expected_panics_require_the_backend_signal_and_message() -> Result<()> {
    let root = tempfile::tempdir()?;
    let sealed = Sealed {
        stdlib: root.path().join("stdlib"),
        checkout: root.path().join("checkout"),
        commit: String::new(),
        work_root: root.path().to_owned(),
        worker: Digest::of(b"test worker"),
        image_tools: Digest::of(&[]),
        source: Digest::of(&[]),
    };
    fs::create_dir(&sealed.stdlib)?;
    let harness = root.path().join("harness");
    fs::write(
        &harness,
        "#!/bin/sh\necho 'panicked: abc' >&2\nkill -\"$1\" $$\n",
    )?;
    let list = root.path().join("list");
    for (op, signal) in [("test", "ILL"), ("hosted-test", "ABRT")] {
        for (sent, message, expected) in [
            (signal, "616263", 0),
            (signal, "646566", 1),
            (if signal == "ILL" { "ABRT" } else { "ILL" }, "616263", 1),
        ] {
            fs::write(&list, format!("{sent} example panics {message}\n"))?;
            let work = sealed.stage(
                vec![
                    ("proofs/exe", harness.clone()),
                    ("proofs/list", list.clone()),
                ],
                None,
                false,
            )?;
            let result = work.run(
                &[op.into(), "proofs/exe".into(), "proofs/list".into()],
                &["proofs/report".into()],
                None,
                None,
                None,
                None,
            )?;
            assert_eq!(
                result.status, expected,
                "{op} {sent} {message}: {}",
                result.text
            );
        }
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn ignored_tests_alone_cannot_pass() -> Result<()> {
    let root = tempfile::tempdir()?;
    let sealed = sealed(root.path())?;
    let list = root.path().join("list");
    fs::write(&list, "1 ignored_test ignored\n")?;
    for op in ["test", "hosted-test"] {
        let work = sealed.stage(vec![("proofs/list", list.clone())], None, false)?;
        let result = work.run(
            &[op.into(), "proofs/exe".into(), "proofs/list".into()],
            &["proofs/report".into()],
            None,
            None,
            None,
            None,
        )?;
        assert_eq!(result.status, 1);
        assert!(
            result.text.contains("0 passed, 0 failed"),
            "{}",
            result.text
        );
    }
    Ok(())
}
