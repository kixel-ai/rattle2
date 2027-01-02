//! Tests for the missing-GDB probe handshake between `lines::DEBUGGER`, `run.sh`, and `Programs::parse`.

use super::kit::lines;
use super::kit::platforms::{Place, Program, Programs, Says};
use super::kit::tools::{self, LIMIT};
use mir2llvm::NativeTarget;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    let cwd = std::env::current_dir().expect("current dir");
    cwd.ancestors()
        .find(|it| it.join("snek.toml").exists())
        .expect("repo root with snek.toml")
        .to_path_buf()
}

fn fixture(folder: &Path, programs: Vec<Program>) -> Programs {
    Programs::bundle(folder, NativeTarget::LinuxArm64, programs)
        .expect("write programs.txt and run.sh")
}

#[test]
fn parse_skips_only_debugger_no_debugger_and_fails_closed() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let root = repo_root();
    let bundle = fixture(
        tmp.path(),
        vec![
            Program {
                name: "ok".into(),
                says: Says::Nothing,
            },
            Program {
                name: "gdb-O3".into(),
                says: Says::Debugger(3),
            },
        ],
    );

    // Missing GDB skips even when GNU `timeout` prepends stderr warnings.
    let said = concat!(
        "\n= ok 0\n",
        "timeout: warning: timer_create: Operation not permitted\n",
        "\n= gdb-O3 no-debugger\n",
    );
    let summary = bundle
        .parse(&root, said)
        .expect("missing gdb with timeout noise must skip");
    assert_eq!(summary, "1 programs, and 1 more need GDB");

    // A non-debugger program reporting `no-debugger` still fails closed.
    let err = bundle
        .parse(&root, "\n= ok no-debugger\n\n= gdb-O3 no-debugger\n")
        .expect_err("non-debugger skip must fail closed");
    assert!(err.contains("ok: it ended with no-debugger"), "{err}");

    // Non-zero debugger exit without the marker fails closed.
    let err = bundle
        .parse(&root, "\n= ok 0\ncrashed\n= gdb-O3 139\n")
        .expect_err("non-zero gdb exit must fail");
    assert!(err.contains("gdb-O3: it ended with 139"), "{err}");

    // Zero-exit bad GDB output fails closed.
    let err = bundle
        .parse(&root, "\n= ok 0\nno debugger\n= gdb-O3 0\n")
        .expect_err("spoofed gdb output must fail");
    assert!(err.contains("gdb-O3:"), "{err}");
}

#[cfg(unix)]
mod unix {
    use super::*;
    use std::os::unix::fs::symlink;
    use std::process::Command;

    fn find_in_path(name: &str) -> PathBuf {
        let path = std::env::var_os("PATH").expect("PATH");
        std::env::split_paths(&path)
            .map(|dir| dir.join(name))
            .find(|candidate| candidate.is_file())
            .unwrap_or_else(|| panic!("tool `{name}` not found on PATH"))
    }

    /// Writes and `chmod +x`s a script in a short-lived child so this multi-threaded test process
    /// never holds a writable descriptor to the script inode across another test's fork (avoiding ETXTBSY).
    fn write_exec(path: &Path, body: &str) {
        let status = Command::new("/bin/sh")
            .args([
                "-c",
                "printf '%s' \"$2\" > \"$1\" && chmod 0755 \"$1\"",
                "sh",
            ])
            .arg(path)
            .arg(body)
            .status()
            .expect("write script");
        assert!(status.success(), "write {}: {status}", path.display());
    }

    /// Creates a hermetic PATH directory with only the named host tools (never `gdb` unless added explicitly).
    fn hermetic_bin(dir: &Path, tools: &[&str]) {
        std::fs::create_dir_all(dir).expect("bin dir");
        for name in tools {
            let target = find_in_path(name);
            symlink(target, dir.join(name)).expect("symlink tool");
        }
    }

    fn write_bundle_scripts(bundle: &Programs, ok_script: &str) {
        let run = bundle.run_dir();
        write_exec(&run.join("ok"), ok_script);
        let debugger = lines::DEBUGGER.replace("PROGRAM", "lines-O3");
        write_exec(&run.join("gdb-O3"), &debugger);
        std::fs::write(run.join("debugger.gdb"), lines::DEBUGGED).expect("debugger.gdb");
    }

    fn run_with_path(bundle: &Programs, place: &Place, path_dir: &Path) -> Result<String, String> {
        let root = repo_root();
        let mut cmd = bundle.command(&root, place)?;
        cmd.env("PATH", path_dir);
        let said = tools::run_within(&mut cmd, LIMIT)?;
        bundle.parse(&root, &said)
    }

    #[test]
    fn missing_gdb_with_timeout_stderr_noise_skips_cleanly_here() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let bundle = fixture(
            tmp.path(),
            vec![
                Program {
                    name: "ok".into(),
                    says: Says::Nothing,
                },
                Program {
                    name: "gdb-O3".into(),
                    says: Says::Debugger(3),
                },
            ],
        );
        write_bundle_scripts(&bundle, "#!/usr/bin/env bash\nexit 0\n");

        let bin = tmp.path().join("bin");
        hermetic_bin(&bin, &["bash", "chmod", "dirname", "env", "head", "rm"]);
        write_exec(
            &bin.join("timeout"),
            "#!/usr/bin/env bash\nprintf 'timeout: warning: timer_create: Operation not permitted\\n' >&2\nshift\nexec \"$@\"\n",
        );

        let summary = run_with_path(&bundle, &Place::Here(Vec::new()), &bin)
            .expect("missing gdb with timeout noise must skip");
        assert_eq!(summary, "1 programs, and 1 more need GDB");
    }

    #[test]
    fn gdb_crash_timeout_mismatch_and_non_debugger_spoof_fail_here() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let bundle = fixture(
            tmp.path(),
            vec![
                Program {
                    name: "ok".into(),
                    says: Says::Nothing,
                },
                Program {
                    name: "gdb-O3".into(),
                    says: Says::Debugger(3),
                },
            ],
        );
        write_bundle_scripts(&bundle, "#!/usr/bin/env bash\nexit 0\n");

        let base_tools = ["bash", "chmod", "dirname", "env", "head", "rm"];

        // 1. GDB crash (exit 139) fails.
        let bin_crash = tmp.path().join("bin-crash");
        hermetic_bin(&bin_crash, &base_tools);
        write_exec(
            &bin_crash.join("timeout"),
            "#!/usr/bin/env bash\nshift\nexec \"$@\"\n",
        );
        write_exec(
            &bin_crash.join("gdb"),
            "#!/usr/bin/env bash\necho segfault >&2\nexit 139\n",
        );
        let err = run_with_path(&bundle, &Place::Here(Vec::new()), &bin_crash)
            .expect_err("crashing gdb must fail");
        assert!(err.contains("gdb-O3: it ended with 139"), "{err}");

        // 2. GDB exiting 127 (without missing-gdb marker) fails.
        let bin_127 = tmp.path().join("bin-127");
        hermetic_bin(&bin_127, &base_tools);
        write_exec(
            &bin_127.join("timeout"),
            "#!/usr/bin/env bash\nshift\nexec \"$@\"\n",
        );
        write_exec(&bin_127.join("gdb"), "#!/usr/bin/env bash\nexit 127\n");
        let err = run_with_path(&bundle, &Place::Here(Vec::new()), &bin_127)
            .expect_err("gdb exiting 127 must fail");
        assert!(err.contains("gdb-O3: it ended with 127"), "{err}");

        // 3. GDB timeout (timeout returns 124) fails.
        let bin_timeout = tmp.path().join("bin-timeout");
        hermetic_bin(&bin_timeout, &base_tools);
        write_exec(
            &bin_timeout.join("timeout"),
            "#!/usr/bin/env bash\nexit 124\n",
        );
        write_exec(&bin_timeout.join("gdb"), "#!/usr/bin/env bash\nexit 0\n");
        let err = run_with_path(&bundle, &Place::Here(Vec::new()), &bin_timeout)
            .expect_err("timed-out gdb must fail");
        assert!(err.contains("gdb-O3: it ended with 124"), "{err}");

        // 4. GDB mismatch / spoofed "no debugger" output fails.
        for fake_out in [
            "no debugger",
            "Breakpoint 1, c_abi::crowded (a=<optimized out>) at rattle/c_abi/src/lib.rt:69\na = <optimized out>",
        ] {
            let bin_bad = tmp.path().join(format!("bin-bad-{}", fake_out.len()));
            hermetic_bin(&bin_bad, &base_tools);
            write_exec(
                &bin_bad.join("timeout"),
                "#!/usr/bin/env bash\nshift\nexec \"$@\"\n",
            );
            write_exec(
                &bin_bad.join("gdb"),
                &format!("#!/usr/bin/env bash\nprintf '%s\\n' '{fake_out}'\nexit 0\n"),
            );
            let err = run_with_path(&bundle, &Place::Here(Vec::new()), &bin_bad)
                .expect_err("bad gdb output must fail");
            assert!(err.contains("gdb-O3:"), "{err}");
        }

        // 5. Non-debugger program writing the marker file and exiting 127 still fails closed.
        write_bundle_scripts(
            &bundle,
            "#!/usr/bin/env bash\n: >\"$MIR2LLVM_NO_DEBUGGER\"\nexit 127\n",
        );
        let bin_missing = tmp.path().join("bin-missing");
        hermetic_bin(&bin_missing, &base_tools);
        write_exec(
            &bin_missing.join("timeout"),
            "#!/usr/bin/env bash\nshift\nexec \"$@\"\n",
        );
        let err = run_with_path(&bundle, &Place::Here(Vec::new()), &bin_missing)
            .expect_err("non-debugger program must not skip");
        assert!(err.contains("ok: it ended with no-debugger"), "{err}");

        // 6. Missing `timeout` itself (exit 127 before running DEBUGGER) fails closed, not skipped.
        write_bundle_scripts(&bundle, "#!/usr/bin/env bash\nexit 0\n");
        let bin_no_timeout = tmp.path().join("bin-no-timeout");
        hermetic_bin(&bin_no_timeout, &base_tools);
        let err = run_with_path(&bundle, &Place::Here(Vec::new()), &bin_no_timeout)
            .expect_err("missing timeout must fail closed");
        assert!(err.contains("gdb-O3: it ended with 127"), "{err}");
    }

    #[test]
    fn present_gdb_with_timeout_stderr_noise_still_passes_here() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let bundle = fixture(
            tmp.path(),
            vec![Program {
                name: "gdb-O3".into(),
                says: Says::Debugger(3),
            }],
        );
        write_bundle_scripts(&bundle, "#!/usr/bin/env bash\nexit 0\n");

        let bin = tmp.path().join("bin");
        hermetic_bin(&bin, &["bash", "chmod", "dirname", "env", "head", "rm"]);
        write_exec(
            &bin.join("timeout"),
            "#!/usr/bin/env bash\nprintf 'timeout: warning: timer_create: Operation not permitted\\n' >&2\nshift\nexec \"$@\"\n",
        );
        write_exec(
            &bin.join("gdb"),
            concat!(
                "#!/usr/bin/env bash\n",
                "printf '%s\\n' \\\n",
                "  'Breakpoint 1, c_abi::crowded (a=1, b=2, c=3, d=4, visit=..., sample=..., side=..., last=6) at rattle/c_abi/src/lib.rt:69' \\\n",
                "  'a = 1' \\\n",
                "  'b = 2' \\\n",
                "  'c = 3' \\\n",
                "  'd = 4' \\\n",
                "  'visit = <optimized out>' \\\n",
                "  'sample = {_0 = 5, _1 = 0, _2 = 0}' \\\n",
                "  'side = {<No data fields>}' \\\n",
                "  'last = 6' \\\n",
                "  'Breakpoint 2, c_abi::nth (values=..., index=1, visit=...) at rattle/c_abi/src/lib.rt:40' \\\n",
                "  'values = {_0 = 0x1, _1 = 3}' \\\n",
                "  'index = 1' \\\n",
                "  'visit = <optimized out>'\n",
            ),
        );

        let summary = run_with_path(&bundle, &Place::Here(Vec::new()), &bin)
            .expect("valid gdb output with timeout noise must pass");
        assert_eq!(summary, "1 programs");
    }

    #[test]
    fn probe_runs_on_remote_host_for_place_there() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let remote_root = tmp.path().join("remote-tmp");
        std::fs::create_dir_all(&remote_root).expect("remote tmp");
        let bundle = fixture(
            tmp.path(),
            vec![
                Program {
                    name: "ok".into(),
                    says: Says::Nothing,
                },
                Program {
                    name: "gdb-O3".into(),
                    says: Says::Debugger(3),
                },
            ],
        );
        write_bundle_scripts(&bundle, "#!/usr/bin/env bash\nexit 0\n");

        let place = Place::There {
            host: "remote-host".into(),
            folder: remote_root.display().to_string(),
            prefix: String::new(),
        };

        // Case A: local host has `gdb`, remote host lacks `gdb` and has noisy `timeout` -> named skip.
        let local_bin_a = tmp.path().join("local-a");
        let remote_bin_a = tmp.path().join("remote-a");
        hermetic_bin(&local_bin_a, &["bash", "tar"]);
        write_exec(
            &local_bin_a.join("gdb"),
            "#!/usr/bin/env bash\necho local gdb should not run >&2\nexit 99\n",
        );
        hermetic_bin(
            &remote_bin_a,
            &[
                "bash", "chmod", "dirname", "env", "head", "mktemp", "rm", "tar",
            ],
        );
        write_exec(
            &remote_bin_a.join("timeout"),
            "#!/usr/bin/env bash\nprintf 'timeout: warning: timer_create: Operation not permitted\\n' >&2\nshift\nexec \"$@\"\n",
        );
        write_exec(
            &local_bin_a.join("ssh"),
            &format!(
                "#!/usr/bin/env bash\n# Ignore -S none <host> and run remote command under remote PATH.\nshift 3\nPATH='{}' exec bash -c \"$1\"\n",
                remote_bin_a.display()
            ),
        );
        let summary = run_with_path(&bundle, &place, &local_bin_a)
            .expect("remote missing gdb with noisy timeout must skip");
        assert_eq!(summary, "1 programs, and 1 more need GDB");

        // Case B: local host lacks `gdb`, remote host has a crashing `gdb` -> fails closed.
        let local_bin_b = tmp.path().join("local-b");
        let remote_bin_b = tmp.path().join("remote-b");
        hermetic_bin(&local_bin_b, &["bash", "tar"]);
        hermetic_bin(
            &remote_bin_b,
            &[
                "bash", "chmod", "dirname", "env", "head", "mktemp", "rm", "tar",
            ],
        );
        write_exec(
            &remote_bin_b.join("timeout"),
            "#!/usr/bin/env bash\nshift\nexec \"$@\"\n",
        );
        write_exec(&remote_bin_b.join("gdb"), "#!/usr/bin/env bash\nexit 139\n");
        write_exec(
            &local_bin_b.join("ssh"),
            &format!(
                "#!/usr/bin/env bash\nshift 3\nPATH='{}' exec bash -c \"$1\"\n",
                remote_bin_b.display()
            ),
        );
        let err = run_with_path(&bundle, &place, &local_bin_b)
            .expect_err("remote crashing gdb must fail even when local lacks gdb");
        assert!(err.contains("gdb-O3: it ended with 139"), "{err}");

        // Case C: remote timeout (124) fails closed.
        let local_bin_c = tmp.path().join("local-c");
        let remote_bin_c = tmp.path().join("remote-c");
        hermetic_bin(&local_bin_c, &["bash", "tar"]);
        hermetic_bin(
            &remote_bin_c,
            &[
                "bash", "chmod", "dirname", "env", "head", "mktemp", "rm", "tar",
            ],
        );
        write_exec(
            &remote_bin_c.join("timeout"),
            "#!/usr/bin/env bash\nexit 124\n",
        );
        write_exec(
            &local_bin_c.join("ssh"),
            &format!(
                "#!/usr/bin/env bash\nshift 3\nPATH='{}' exec bash -c \"$1\"\n",
                remote_bin_c.display()
            ),
        );
        let err = run_with_path(&bundle, &place, &local_bin_c)
            .expect_err("remote timeout must fail closed");
        assert!(err.contains("gdb-O3: it ended with 124"), "{err}");
    }
}
