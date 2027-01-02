//! The process environment and command setup that affect every tester verdict.

#[cfg(target_os = "macos")]
use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
#[cfg(target_os = "macos")]
use std::process::Output;
#[cfg(target_os = "macos")]
use std::process::Stdio;
use std::process::{Command, ExitStatus};
#[cfg(target_os = "macos")]
use std::sync::mpsc;
#[cfg(target_os = "macos")]
use std::thread;
#[cfg(target_os = "macos")]
use std::time::Duration;

/// What a test program may use, in seconds of CPU. With a mistake in `mir2rs` a loop may never end, and all of them together would
/// keep the host busy until someone looks.
const MOST_CPU: u32 = 200;
#[cfg(target_os = "macos")]
const ASAN_STARTUP_TIMEOUT: Duration = Duration::from_secs(5);

pub type Environment = BTreeMap<OsString, OsString>;

/// This process's own variables, without what `cargo run` adds for the program that it runs, which would tell another Cargo and
/// the tests that they are part of `snek`, and without what has tests take few inputs, which only a target says.
pub fn inherited() -> Environment {
    let is_ours = |name: &OsStr| {
        let name = name.to_string_lossy();
        matches!(
            &*name,
            "CARGO"
                | "CARGO_MANIFEST_DIR"
                | "CARGO_MANIFEST_PATH"
                | "CARGO_PRIMARY_PACKAGE"
                | "RUST_RECURSION_COUNT"
                | "SNEK_SMOKE"
        ) || name.starts_with("CARGO_PKG_")
            || name.starts_with("CARGO_BIN_")
    };
    let mut found: Environment = std::env::vars_os().filter(|it| !is_ours(&it.0)).collect();
    let built = std::env::current_exe().ok();
    let built = built.as_deref().and_then(Path::parent);
    for name in LIBRARIES {
        if let Some(folders) = found.remove(OsStr::new(name))
            && let Some(own) = without_cargos(&folders, built)
        {
            found.insert(name.into(), own);
        }
    }
    // On a Mac, AddressSanitizer looks for leaks only when asked to.
    let mut options = OsString::from("detect_leaks=1");
    if let Some(own) = found.get(OsStr::new("ASAN_OPTIONS")) {
        options.push(":");
        options.push(own);
    }
    found.insert("ASAN_OPTIONS".into(), options);
    found
}

pub const LIBRARIES: [&str; 2] = ["LD_LIBRARY_PATH", "DYLD_FALLBACK_LIBRARY_PATH"];

pub fn without_cargos(folders: &OsStr, built: Option<&Path>) -> Option<OsString> {
    let is_cargos = |it: &PathBuf| {
        built.is_some_and(|built| it.starts_with(built))
            || (it.ends_with("lib") && it.to_string_lossy().contains("/lib/rustlib/"))
    };
    let own: Vec<_> = std::env::split_paths(folders)
        .filter(|it| !it.as_os_str().is_empty() && !is_cargos(it))
        .collect();
    let own = std::env::join_paths(own).ok()?;
    (!own.is_empty()).then_some(own)
}

pub fn which(environment: &Environment, name: &str) -> Option<PathBuf> {
    let folders = environment.get(OsStr::new("PATH"))?;
    let mut programs = std::env::split_paths(folders).map(|it| it.join(name));
    programs.find(|it| {
        use std::os::unix::fs::PermissionsExt;
        it.metadata()
            .is_ok_and(|it| it.is_file() && it.permissions().mode() & 0o111 != 0)
    })
}

/// A command with only these variables.
pub fn command(
    environment: &Environment,
    name: &OsStr,
    more: &BTreeMap<String, String>,
) -> Command {
    let found = name
        .to_str()
        .filter(|it| !it.contains('/'))
        .and_then(|it| which(environment, it));
    let mut command = Command::new(found.as_deref().map_or(name, Path::as_os_str));
    command.env_clear().envs(environment).envs(more);
    command
}

/// Check that the host's AddressSanitizer runtimes can start before building a target that relies on them.
///
/// A Darwin sanitizer runtime can stall before `main`, so the tester's CPU limit cannot catch it. Keep this as a diagnostic guard: a
/// broken runtime is an error, never a reason to skip ASan.
#[cfg(target_os = "macos")]
pub fn probe_asan(
    environment: &Environment,
    target_environment: &BTreeMap<String, String>,
) -> Result<()> {
    use crate::unix::{Signal, kill_process_group};
    use std::os::unix::process::CommandExt;

    let compiler =
        which(environment, "clang").context("ASan startup probe needs `clang` on PATH")?;
    let rustc = which(environment, "rustc").context("ASan startup probe needs `rustc` on PATH")?;
    let folder = tempfile::tempdir().context("ASan startup probe can't make a temporary folder")?;
    let c_source = folder.path().join("main.c");
    let c_binary = folder.path().join("main-c");
    std::fs::write(&c_source, "int main(void) { return 0; }\n")
        .context("ASan startup probe can't write its C source")?;

    let mut build = command(environment, OsStr::new("clang"), &BTreeMap::new());
    let built = build
        .args(["-O0", "-fsanitize=address"])
        .arg(&c_source)
        .args(["-o"])
        .arg(&c_binary)
        .output()
        .context("ASan startup probe can't run clang")?;
    ensure!(
        built.status.success(),
        "ASan startup probe couldn't compile with {}:\n{}",
        compiler.display(),
        String::from_utf8_lossy(&built.stderr).trim()
    );

    let diagnostic = |program: &str, args: &[&str]| -> Result<String> {
        let output = command(environment, OsStr::new(program), &BTreeMap::new())
            .args(args)
            .output()
            .with_context(|| format!("ASan startup probe can't inspect `{program}`"))?;
        Ok(format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ))
    };
    let compiler_version = diagnostic("clang", &["--version"])?;
    let c_runtime = diagnostic(
        "otool",
        &["-L", c_binary.to_str().context("probe path isn't UTF-8")?],
    )?;
    let cc = diagnostic("cc", &["--version"])?;
    let shell = diagnostic(
        "sh",
        &[
            "-c",
            "printf 'shell=%s\\n' \"$0\"; command -v sh; sh --version 2>&1 | head -1",
        ],
    )?;

    let rust_source = folder.path().join("main.rs");
    let rust_binary = folder.path().join("main-rust");
    std::fs::write(&rust_source, "fn main() {}\n")
        .context("ASan startup probe can't write its Rust source")?;
    let mut rust_build = command(environment, OsStr::new("rustc"), &BTreeMap::new());
    let rust_built = rust_build
        .envs(target_environment)
        .env("RUSTC_BOOTSTRAP", "1")
        .args([
            "--edition=2024",
            "-Zsanitizer=address",
            "-Copt-level=2",
            "-Clinker=clang",
        ])
        .arg(&rust_source)
        .args(["-o"])
        .arg(&rust_binary)
        .output()
        .context("ASan startup probe can't run rustc")?;
    ensure!(
        rust_built.status.success(),
        "ASan startup probe couldn't compile with {}:\n{}",
        rustc.display(),
        String::from_utf8_lossy(&rust_built.stderr).trim()
    );
    let rust_runtime = diagnostic(
        "otool",
        &[
            "-L",
            rust_binary.to_str().context("probe path isn't UTF-8")?,
        ],
    )?;

    let run = |binary: &Path, name: &str, runtime: &str| -> Result<Output> {
        let mut command = command(environment, binary.as_os_str(), &BTreeMap::new());
        command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0);
        let child = command
            .spawn()
            .with_context(|| format!("ASan {name} startup probe can't start its binary"))?;
        let pid = i32::try_from(child.id()).context("ASan startup probe PID doesn't fit in i32")?;
        let (sender, receiver) = mpsc::sync_channel(1);
        thread::spawn(move || sender.send(child.wait_with_output()));
        match receiver.recv_timeout(ASAN_STARTUP_TIMEOUT) {
            Ok(result) => result.context("ASan startup probe couldn't wait for its binary"),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                kill_process_group(pid, Signal::KILL)
                    .context("ASan startup probe couldn't stop its hung binary")?;
                let _ = receiver.recv();
                anyhow::bail!(
                    "ASan {name} startup probe timed out after {}s before `main`\ncompiler: {}\ncompiler version:\n{}\nlinked runtime:\n{}\ncc:\n{}\nshell:\n{}",
                    ASAN_STARTUP_TIMEOUT.as_secs(),
                    compiler.display(),
                    compiler_version.trim(),
                    runtime.trim(),
                    cc.trim(),
                    shell.trim()
                );
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                anyhow::bail!("ASan startup probe waiter stopped unexpectedly")
            }
        }
    };

    let c_result = run(&c_binary, "C", &c_runtime)?;
    ensure!(
        c_result.status.success(),
        "ASan C startup probe exited unsuccessfully ({})\ncompiler: {}\ncompiler version:\n{}\nlinked runtime:\n{}\ncc:\n{}\nshell:\n{}\nstdout:\n{}\nstderr:\n{}",
        c_result.status,
        compiler.display(),
        compiler_version.trim(),
        c_runtime.trim(),
        cc.trim(),
        shell.trim(),
        String::from_utf8_lossy(&c_result.stdout).trim(),
        String::from_utf8_lossy(&c_result.stderr).trim()
    );
    let rust_result = run(&rust_binary, "Rust", &rust_runtime)?;
    ensure!(
        rust_result.status.success(),
        "ASan Rust startup probe exited unsuccessfully ({})\nrustc: {}\ncompiler version:\n{}\nlinked runtime:\n{}\ncc:\n{}\nshell:\n{}\nstdout:\n{}\nstderr:\n{}",
        rust_result.status,
        rustc.display(),
        compiler_version.trim(),
        rust_runtime.trim(),
        cc.trim(),
        shell.trim(),
        String::from_utf8_lossy(&rust_result.stdout).trim(),
        String::from_utf8_lossy(&rust_result.stderr).trim()
    );
    println!(
        "ASan startup probe passed\ncompiler: {}\ncompiler version:\n{}\nC runtime:\n{}\nRust runtime:\n{}\ncc:\n{}\nshell:\n{}",
        compiler.display(),
        compiler_version.trim(),
        c_runtime.trim(),
        rust_runtime.trim(),
        cc.trim(),
        shell.trim()
    );
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn probe_asan(
    _environment: &Environment,
    _target_environment: &BTreeMap<String, String>,
) -> anyhow::Result<()> {
    Ok(())
}

/// The command that runs this program with a limit on the CPU time of each of its processes.
pub fn limited(
    environment: &Environment,
    program: impl AsRef<OsStr>,
    more: &BTreeMap<String, String>,
) -> Command {
    limited_seconds(environment, program, more, MOST_CPU)
}

/// Set only the soft CPU time limit (in seconds), keeping the current hard limit unchanged so
/// exceeding it delivers `SIGXCPU` instead of `SIGKILL`.
///
/// Kept in `tester` rather than `unix.rs` so test-only changes do not invalidate `SNEK_SANDBOX_DIGEST`.
/// Invokes only direct `getrlimit`/`setrlimit` syscalls and constructs a stack-only `io::Error`
/// from `errno` on failure, so it is async-signal-safe for `CommandExt::pre_exec`.
fn limit_cpu_soft(seconds: libc::rlim_t) -> std::io::Result<()> {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `limit` is a valid writable `libc::rlimit` and `RLIMIT_CPU` is a valid resource.
    if unsafe { libc::getrlimit(libc::RLIMIT_CPU, &mut limit) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    limit.rlim_cur = if limit.rlim_max == libc::RLIM_INFINITY {
        seconds
    } else {
        seconds.min(limit.rlim_max)
    };
    // SAFETY: `limit` came from `getrlimit` and satisfies `rlim_cur <= rlim_max`.
    if unsafe { libc::setrlimit(libc::RLIMIT_CPU, &limit) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// Like [`limited`], with an explicit soft CPU time limit in seconds.
pub(crate) fn limited_seconds(
    environment: &Environment,
    program: impl AsRef<OsStr>,
    more: &BTreeMap<String, String>,
    seconds: u32,
) -> Command {
    use std::os::unix::process::CommandExt;

    let mut command = command(environment, program.as_ref(), more);
    let limit = libc::rlim_t::from(seconds);
    // Only the soft limit, as the hard one sends SIGKILL, which is also what a host without memory does.
    // SAFETY: `limit_cpu_soft` performs only async-signal-safe `getrlimit`/`setrlimit` syscalls
    // with no heap allocations or locks between `fork` and `exec`.
    unsafe {
        command.pre_exec(move || limit_cpu_soft(limit));
    }
    command
}

/// How Cargo reports a process that ended by a signal.
pub fn number(status: ExitStatus) -> i32 {
    let signal = || status.signal().unwrap_or(1).saturating_neg();
    status.code().unwrap_or_else(signal)
}

pub fn of_signal(status: i32) -> String {
    let status = ExitStatus::from_raw(status.saturating_neg());
    let mut text = format!(
        "\n{}\n",
        status.to_string().replace(" (", ", ").replace(')', "")
    );
    if status.signal() == Some(crate::unix::Signal::XCPU.as_raw()) {
        text.push_str(&format!(
            "It used {MOST_CPU} seconds of CPU, so one of its loops may never end\n"
        ));
    }
    text
}
