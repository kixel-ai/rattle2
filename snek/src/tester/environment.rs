//! The process environment and command setup that affect every tester verdict.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

/// What a test program may use, in seconds of CPU. With a mistake in `mir2rs` a loop may never end, and all of them together would
/// keep the host busy until someone looks. The most that one uses is 40, for the runtime on armv7 in QEMU.
const MOST_CPU: u32 = 200;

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

/// The command that runs this program with a limit on the CPU time of each of its processes.
pub fn limited(
    environment: &Environment,
    program: impl AsRef<OsStr>,
    more: &BTreeMap<String, String>,
) -> Command {
    let mut command = command(environment, OsStr::new("sh"), more);
    // Only the soft limit, as the hard one sends SIGKILL, which is also what a host without memory does.
    let script = format!("ulimit -S -t {MOST_CPU} && exec \"$@\"");
    command.args(["-c", &script, "sh"]).arg(program);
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
