//! The native runner's worker protocol, including the shared open file description on fd 5.
#![cfg(target_os = "linux")]

use std::fs::{self, File};
use std::io::Write;
use std::os::fd::AsRawFd;
use std::os::unix::{
    fs::PermissionsExt,
    process::{CommandExt, ExitStatusExt},
};
use std::process::{Command, Stdio};

#[test]
fn answer_workers_recover_the_only_slot_after_death() -> anyhow::Result<()> {
    // __step checks its parent against the runner's process group leader.
    if std::env::var_os("SNEK_TEST_RUNNER_GROUP").is_none() {
        let status = Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "answer_workers_recover_the_only_slot_after_death",
            ])
            .env("SNEK_TEST_RUNNER_GROUP", "1")
            .process_group(0)
            .status()?;
        assert!(status.success());
        return Ok(());
    }

    let root = tempfile::tempdir()?;
    let path = root.path();
    fs::create_dir_all(path.join("rattle/version/stdlib"))?;
    fs::create_dir(path.join("work"))?;
    let slot = File::create_new(path.join("0"))?;
    let mut cores = File::options()
        .read(true)
        .write(true)
        .create_new(true)
        .open(path.join("cores"))?;
    cores.write_all(&1u64.to_le_bytes())?;
    cores.write_all(path.as_os_str().as_encoded_bytes())?;

    let script = path.join("interpret");
    fs::write(
        &script,
        r#"#!/bin/sh
case "$2" in
    cancel) kill -TERM "$PPID"; kill -STOP "$$" ;;
    crash) kill -KILL "$PPID" ;;
    *) while read -r line; do
        if [ "$line" = bad ]; then kill -KILL "$$"; fi
        echo "$line"
    done ;;
esac
"#,
    )?;
    fs::set_permissions(&script, fs::Permissions::from_mode(0o555))?;
    let cases = path.join("cases");
    let start = |function: &str| -> anyhow::Result<_> {
        let stdlib = path.join("rattle/version/stdlib");
        let input = [
            stdlib.to_str().unwrap(),
            path.to_str().unwrap(),
            "commit",
            "-",
            "0",
            "-",
            "-",
            "1",
            "proofs/result",
            "2",
            script.to_str().unwrap(),
            "proofs/interpret",
            cases.to_str().unwrap(),
            "proofs/cases.txt",
            "--",
            "answers",
            "interpret",
            "slice",
            function,
            "",
        ]
        .join("\0");
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_snek"));
        cmd.arg("__step")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        let fd = cores.as_raw_fd();
        // SAFETY: only async-signal-safe syscalls, with the pool alive through spawn.
        unsafe {
            cmd.pre_exec(move || {
                if libc::dup2(fd, 5) < 0 || libc::fcntl(5, libc::F_SETFD, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let mut child = cmd.spawn()?;
        child.stdin.take().unwrap().write_all(input.as_bytes())?;
        Ok(child)
    };

    fs::write(&cases, "one\ntwo\n")?;
    for how in ["cancel", "crash"] {
        let died = start(how)?.wait_with_output()?;
        if how == "cancel" {
            assert_eq!(died.status.code(), Some(128 + libc::SIGTERM));
        } else {
            assert_eq!(died.status.signal(), Some(libc::SIGKILL));
        }
        assert!(died.stdout.is_empty());
        slot.try_lock()?;
        slot.unlock()?;
        let workers = [start("ok")?, start("ok")?];
        for worker in workers {
            let done = worker.wait_with_output()?;
            assert!(done.status.success());
            assert_eq!(done.stdout, b"status 0\n8 proofs/result\none\ntwo\nend\n");
        }
    }
    fs::write(&cases, "one\nbad\n")?;
    let refused = start("ok")?.wait_with_output()?;
    assert!(refused.status.success());
    assert_eq!(refused.stdout, b"status 137\nend\n");
    fs::write(&cases, "")?;
    let empty = start("ok")?.wait_with_output()?;
    assert!(empty.status.success());
    assert_eq!(empty.stdout, b"status 0\n0 proofs/result\nend\n");
    Ok(())
}
